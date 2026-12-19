// SPDX-License-Identifier: GPL-3.0-only
//! 收起预览时只清理同一个未修改的快存文件（OUT-5 / ADR 0063）。
use std::fs::File;
use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};
use std::path::Path;
use windows::Win32::{Foundation::HANDLE, Storage::FileSystem::*};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) struct Identity {
    volume: u32,
    index: u64,
    created: u64,
    written: u64,
    len: u64,
}

fn open(path: &Path, delete: bool) -> std::io::Result<File> {
    let mut options = File::options();
    options.custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0);
    if delete {
        options
            .access_mode(FILE_READ_ATTRIBUTES.0 | DELETE.0)
            .share_mode(FILE_SHARE_READ.0);
    } else {
        options.access_mode(FILE_READ_ATTRIBUTES.0);
    }
    options.open(path)
}

fn identity(file: &File) -> Option<Identity> {
    let mut i = BY_HANDLE_FILE_INFORMATION::default();
    unsafe {
        GetFileInformationByHandle(HANDLE(file.as_raw_handle()), &mut i).ok()?;
    }
    if i.dwFileAttributes & (FILE_ATTRIBUTE_DIRECTORY.0 | FILE_ATTRIBUTE_REPARSE_POINT.0) != 0 {
        return None;
    }
    let pair = |hi: u32, lo: u32| ((hi as u64) << 32) | lo as u64;
    Some(Identity {
        volume: i.dwVolumeSerialNumber,
        index: pair(i.nFileIndexHigh, i.nFileIndexLow),
        created: pair(i.ftCreationTime.dwHighDateTime, i.ftCreationTime.dwLowDateTime),
        written: pair(i.ftLastWriteTime.dwHighDateTime, i.ftLastWriteTime.dwLowDateTime),
        len: pair(i.nFileSizeHigh, i.nFileSizeLow),
    })
}

pub(super) fn record(path: &Path) -> Option<Identity> {
    identity(&open(path, false).ok()?)
}

/// 校验和删除共用一个句柄，防止校验后路径被替换。已移走的文件无需再处理。
pub(super) fn remove(path: &Path, expected: Option<&Identity>) -> bool {
    let file = match open(path, true) {
        Ok(f) => f,
        Err(e) => return e.kind() == std::io::ErrorKind::NotFound,
    };
    if expected.is_none() || identity(&file).as_ref() != expected {
        return false;
    }
    let info = FILE_DISPOSITION_INFO { DeleteFile: true };
    unsafe {
        SetFileInformationByHandle(
            HANDLE(file.as_raw_handle()),
            FileDispositionInfo,
            (&raw const info).cast(),
            size_of::<FILE_DISPOSITION_INFO>() as u32,
        )
        .is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn preserves_changed_and_replaced_files() {
        let d = std::env::temp_dir().join(format!("snipdrop-id-{}", std::process::id()));
        std::fs::create_dir(&d).unwrap();
        let p = d.join("thumb.png");
        let moved = d.join("moved.png");
        std::fs::write(&p, b"old").unwrap();
        let id = record(&p).unwrap();
        std::fs::rename(&p, &moved).unwrap();
        assert!(remove(&p, Some(&id)));
        std::fs::write(&p, b"new").unwrap();
        assert!(!remove(&p, Some(&id)));
        let new_id = record(&p).unwrap();
        std::fs::write(&p, b"changed").unwrap();
        assert!(!remove(&p, Some(&new_id)));
        assert_eq!(std::fs::read(&p).unwrap(), b"changed");
        assert!(remove(&moved, Some(&id)));
        assert!(!moved.exists());
        std::fs::remove_file(p).unwrap();
        std::fs::remove_dir(d).unwrap();
    }
}
