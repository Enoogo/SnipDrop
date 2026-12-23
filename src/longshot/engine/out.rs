// SPDX-License-Identifier: GPL-3.0-only
//! 导出与撤销段：缩略图、整图像素、撤销最后一段。

use super::Canvas;
use std::io::{self, Write};

impl Canvas {
    /// 是否有可撤销的段。
    pub fn can_undo(&self) -> bool {
        !self.segments.is_empty()
    }

    /// 撤销最后一段内容（LNG-10 失败修正入口）。
    pub fn undo_last(&mut self) -> bool {
        let Some((prepend, rows)) = self.segments.pop() else {
            return false;
        };
        if prepend {
            self.rows.remove_top(rows);
            self.doc_start += i64::from(rows);
        } else {
            self.rows.remove_bottom(rows);
            self.doc_end -= i64::from(rows);
        }
        self.content_rows = self.rows.height();
        true
    }

    /// 取整图第 `y` 行（含页眉与页脚）。
    pub(in crate::longshot) fn read_row(&self, y: u32, row: &mut [u8]) -> io::Result<()> {
        if y < self.header_h {
            let off = y as usize * row.len();
            row.copy_from_slice(&self.header[off..off + row.len()]);
        } else if y < self.header_h + self.content_rows {
            self.rows.read(y - self.header_h, row)?;
        } else {
            let off = (y - self.header_h - self.content_rows) as usize * row.len();
            row.copy_from_slice(&self.footer[off..off + row.len()]);
        }
        Ok(())
    }

    /// 生成整图缩略图（LNG-3 预览）：最近邻抽样，等比缩放到 `max_w × max_h` 内。
    /// 成本只与目标尺寸相关，与拼接图高度无关（不先合成整张大图）。
    pub fn thumbnail(&self, max_w: u32, max_h: u32) -> Option<tiny_skia::Pixmap> {
        let (sw, sh) = (self.w, self.height());
        if sw == 0 || sh == 0 || max_w == 0 || max_h == 0 {
            return None;
        }
        // 等比缩放：宽高都不超过上限
        let scale = (max_w as f32 / sw as f32).min(max_h as f32 / sh as f32);
        let tw = ((sw as f32 * scale) as u32).clamp(1, max_w);
        let th = ((sh as f32 * scale) as u32).clamp(1, max_h);
        let mut out = vec![0u8; (tw * th * 4) as usize];
        let dst_stride = tw as usize * 4;
        let mut row = vec![0; sw as usize * 4];
        for y in 0..th {
            let sy = (y as u64 * sh as u64 / th as u64) as u32;
            self.read_row(sy, &mut row).ok()?;
            let dst = y as usize * dst_stride;
            for x in 0..tw {
                let sx = (x as u64 * sw as u64 / tw as u64) as usize * 4;
                let d = dst + x as usize * 4;
                if let Some(px) = row.get(sx..sx + 4) {
                    out[d..d + 4].copy_from_slice(px);
                }
            }
        }
        tiny_skia::Pixmap::from_vec(out, tiny_skia::IntSize::from_wh(tw, th)?)
    }

    /// 导出画布像素（页眉 + 内容 + 页脚）。
    pub fn to_pixmap(&self) -> Option<tiny_skia::Pixmap> {
        let size = tiny_skia::IntSize::from_wh(self.w, self.height())?;
        let stride = self.w as usize * 4;
        let len = stride.checked_mul(self.height() as usize)?;
        let mut data = Vec::new();
        data.try_reserve_exact(len).ok()?;
        data.resize(len, 0);
        for (y, row) in data.chunks_exact_mut(stride).enumerate() {
            self.read_row(y as u32, row).ok()?;
        }
        tiny_skia::Pixmap::from_vec(data, size)
    }

    pub fn encode(&self, output: impl Write) -> Result<(), png::EncodingError> {
        let mut encoder = png::Encoder::new(output, self.w, self.height());
        encoder.set_color(png::ColorType::Rgba);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_compression(png::Compression::Fast);
        let mut writer = encoder.write_header()?;
        let mut stream = writer.stream_writer_with_size(128 * 1024)?;
        let mut row = vec![0; self.w as usize * 4];
        for y in 0..self.height() {
            self.read_row(y, &mut row)?;
            stream.write_all(&row)?;
        }
        stream.finish()?;
        writer.finish()
    }
}
