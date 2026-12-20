// SPDX-License-Identifier: GPL-3.0-only
//! LNG-4/7 按滚动段索引。负行号用于向上拼接，超出内存预算后新段写入临时文件。
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{self, Seek, SeekFrom, Write};
use std::os::windows::fs::{FileExt, OpenOptionsExt};
use windows::Win32::Storage::FileSystem::{FILE_ATTRIBUTE_TEMPORARY, FILE_FLAG_DELETE_ON_CLOSE};

const RAM: usize = 64 << 20;
type Mask = (u32, u32, [u8; 4]);

enum Block {
    Memory(Vec<u8>),
    Disk(u64),
}

pub struct RowBuffer {
    stride: usize,
    blocks: BTreeMap<i64, Block>,
    first: i64,
    end: i64,
    resident: usize,
    budget: usize,
    spill: Option<File>,
}

impl RowBuffer {
    pub fn new(w: u32) -> Self {
        Self {
            stride: w as usize * 4,
            blocks: BTreeMap::new(),
            first: 0,
            end: 0,
            resident: 0,
            budget: RAM,
            spill: None,
        }
    }
    #[cfg(test)]
    pub fn force_spill(&mut self) {
        self.budget = 0;
    }
    pub fn height(&self) -> u32 {
        (self.end - self.first) as u32
    }

    fn store(&mut self, bytes: Vec<u8>) -> io::Result<Block> {
        if self.resident + bytes.len() <= self.budget {
            self.resident += bytes.len();
            return Ok(Block::Memory(bytes));
        }
        if self.spill.is_none() {
            static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
            let n = ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            let path = std::env::temp_dir().join(format!("snipdrop-{}-{n}.tmp", std::process::id()));
            self.spill = Some(
                File::options()
                    .read(true)
                    .write(true)
                    .create_new(true)
                    .share_mode(0)
                    .attributes(FILE_ATTRIBUTE_TEMPORARY.0)
                    .custom_flags(FILE_FLAG_DELETE_ON_CLOSE.0)
                    .open(path)?,
            );
        }
        let file = self.spill.as_mut().unwrap();
        let offset = file.seek(SeekFrom::End(0))?;
        file.write_all(&bytes)?;
        Ok(Block::Disk(offset))
    }

    pub fn insert(&mut self, src: &[u8], y0: u32, y1: u32, masks: &[Mask], front: bool) -> io::Result<()> {
        let s = self.stride;
        if y0 >= y1 {
            return Ok(());
        }
        let data = src
            .get(y0 as usize * s..y1 as usize * s)
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        let mut bytes = data.to_vec();
        if !masks.is_empty() {
            for row in bytes.chunks_exact_mut(s) {
                mask_row(row, masks)
            }
        }
        let block = self.store(bytes)?;
        let n = i64::from(y1 - y0);
        let start = if front {
            self.first -= n;
            self.first
        } else {
            self.end += n;
            self.end - n
        };
        self.blocks.insert(start, block);
        Ok(())
    }

    pub fn read(&self, y: u32, dst: &mut [u8]) -> io::Result<()> {
        let at = self.first + i64::from(y);
        let (&start, block) = self
            .blocks
            .range(..=at)
            .next_back()
            .ok_or(io::ErrorKind::UnexpectedEof)?;
        let off = (at - start) as u64 * self.stride as u64;
        match block {
            Block::Memory(data) => dst.copy_from_slice(&data[off as usize..off as usize + self.stride]),
            Block::Disk(pos) => {
                let file = self.spill.as_ref().unwrap();
                let mut done = 0;
                while done < dst.len() {
                    let n = file.seek_read(&mut dst[done..], pos + off + done as u64)?;
                    if n == 0 {
                        return Err(io::ErrorKind::UnexpectedEof.into());
                    }
                    done += n;
                }
            }
        }
        Ok(())
    }

    fn discard(&mut self, key: i64) {
        if let Some(Block::Memory(data)) = self.blocks.remove(&key) {
            self.resident -= data.len()
        }
    }
    pub fn remove_top(&mut self, n: u32) {
        self.first = (self.first + i64::from(n)).min(self.end);
        while let Some(&key) = self.blocks.keys().next() {
            if self.blocks.keys().nth(1).copied().unwrap_or(self.end) > self.first {
                break;
            }
            self.discard(key);
        }
        // 裁掉首帧页眉后对齐索引，避免后续向上拼接覆盖残留的首段键。
        if let Some(&key) = self.blocks.keys().next()
            && key < self.first
        {
            let skip = (self.first - key) as usize * self.stride;
            let mut b = self.blocks.remove(&key).unwrap();
            match &mut b {
                Block::Memory(v) => {
                    v.drain(..skip);
                    self.resident -= skip;
                }
                Block::Disk(offset) => *offset += skip as u64,
            }
            self.blocks.insert(self.first, b);
        }
    }
    pub fn remove_bottom(&mut self, n: u32) {
        self.end = (self.end - i64::from(n)).max(self.first);
        while let Some(&key) = self.blocks.keys().next_back() {
            if key < self.end && self.first < self.end {
                break;
            }
            self.discard(key);
        }
    }
}

/// 把一行的若干列区间填成给定颜色（粘滞侧栏的底色，检测时算好一份）。
fn mask_row(row: &mut [u8], masks: &[(u32, u32, [u8; 4])]) {
    for &(a, b, color) in masks {
        for x in a..b {
            let o = x as usize * 4;
            if o + 4 <= row.len() {
                row[o..o + 4].copy_from_slice(&color);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn spill_both_directions_trim_and_undo() {
        for budget in [0, 16, RAM] {
            let mut buf = RowBuffer::new(2);
            buf.budget = budget;
            let src: Vec<_> = (1u8..=5).flat_map(|n| [n; 8]).collect();
            buf.insert(&src, 0, 3, &[], false).unwrap();
            buf.remove_top(1);
            buf.remove_bottom(1);
            buf.insert(&src, 3, 5, &[], true).unwrap();
            buf.insert(&src, 2, 3, &[], false).unwrap();
            for (i, v) in [4, 5, 2, 3].into_iter().enumerate() {
                let mut dst = [0; 8];
                buf.read(i as u32, &mut dst).unwrap();
                assert_eq!(dst, [v; 8]);
            }
            buf.remove_top(2);
            buf.remove_bottom(1);
            assert_eq!(buf.height(), 1);
            assert!(buf.insert(&src, 8, 9, &[], false).is_err());
        }
    }
}
