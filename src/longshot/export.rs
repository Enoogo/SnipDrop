// SPDX-License-Identifier: GPL-3.0-only
//! LNG-7 PNG 始终按行写入。超大图不分配完整 Pixmap，剪贴板只分配一次 DIB。
use super::{engine::Canvas, main_owner};
use crate::i18n::LongshotKey as L;
use std::{io::Write, path::Path};
use windows::Win32::{
    Foundation::{GlobalFree, HANDLE},
    Graphics::Gdi::{BI_RGB, BITMAPINFOHEADER},
    System::{
        DataExchange::{CloseClipboard, EmptyClipboard, OpenClipboard, SetClipboardData},
        Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalUnlock},
        Ole::CF_DIB,
        SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
    },
    UI::WindowsAndMessaging::{MB_ICONERROR, MB_OK},
};

pub(super) fn supported(ext: &str, side: u32) -> bool {
    match ext {
        "webp" => side <= 16383,
        "jpg" | "jpeg" => side <= 65535,
        _ => true,
    }
}
fn png(canvas: &Canvas, path: &Path) -> Result<(), String> {
    static ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let n = ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let pending = path.with_file_name(format!(".snipdrop-{}-{n}.tmp", std::process::id()));
    let raw = std::fs::File::create_new(&pending).map_err(|e| e.to_string())?;
    let result = (|| {
        let mut file = std::io::BufWriter::new(raw);
        canvas.encode(&mut file).map_err(|e| e.to_string())?;
        file.flush().map_err(|e| e.to_string())?;
        drop(file);
        std::fs::rename(&pending, path).map_err(|e| e.to_string())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(pending);
    }
    result
}
pub(super) fn save(canvas: &Canvas, path: &Path) -> Result<(), String> {
    let ext = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    if !supported(&ext, canvas.height().max(canvas.w)) {
        return Err(L::UsePng.text().into());
    }
    let len = u64::from(canvas.height()) * u64::from(canvas.w) * 4;
    let mut memory = MEMORYSTATUSEX {
        dwLength: size_of::<MEMORYSTATUSEX>() as u32,
        ..Default::default()
    };
    let available = if unsafe { GlobalMemoryStatusEx(&mut memory) }.is_ok() {
        memory.ullAvailPhys.min(memory.ullAvailPageFile)
    } else {
        256 << 20
    };
    let compact = len <= 128 << 20 && len <= available / 6;
    let mut image = None;
    if ext == "png" {
        png(canvas, path)?;
    } else {
        if len > available / 4 {
            return Err(L::UsePng.text().into());
        }
        let pm = canvas.to_pixmap().ok_or(L::UsePng.text())?;
        crate::output::save_file(&pm, path)?;
        if compact {
            image = Some(pm)
        }
    }
    let copied = if compact && let Some(pm) = image.or_else(|| canvas.to_pixmap()) {
        crate::output::copy_to_clipboard(&pm).map(|_| true)
    } else if len <= available / 2 && len <= u32::MAX as u64 {
        copy_large(canvas, len as usize)
    } else {
        Ok(false)
    };
    match copied {
        Ok(true) => {}
        Ok(false) => crate::app::message_box(
            main_owner(),
            &crate::i18n::fill(L::LargeSaved.text(), &[("path", &path.display().to_string())]),
            MB_OK,
        ),
        Err(e) => crate::app::message_box(
            main_owner(),
            &crate::i18n::fill(crate::i18n::OverlayKey::OutputCopyFailed.text(), &[("e", &e)]),
            MB_OK | MB_ICONERROR,
        ),
    }
    Ok(())
}

// CF_DIB 要求整块内存与自下而上的 BGRA。复制完成前不打开剪贴板。
fn copy_large(canvas: &Canvas, len: usize) -> Result<bool, String> {
    let header_size = size_of::<BITMAPINFOHEADER>();
    let stride = canvas.w as usize * 4;
    unsafe {
        let Ok(mem) = GlobalAlloc(GMEM_MOVEABLE, header_size + len) else {
            return Ok(false);
        };
        let p = GlobalLock(mem).cast::<u8>();
        if p.is_null() {
            let _ = GlobalFree(Some(mem));
            return Ok(false);
        }
        p.cast::<BITMAPINFOHEADER>().write(BITMAPINFOHEADER {
            biSize: header_size as u32,
            biWidth: canvas.w as i32,
            biHeight: canvas.height() as i32,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            biSizeImage: len as u32,
            ..Default::default()
        });
        let rows = std::slice::from_raw_parts_mut(p.add(header_size), len);
        let result = rows
            .chunks_exact_mut(stride)
            .rev()
            .enumerate()
            .try_for_each(|(y, row)| {
                canvas.read_row(y as u32, row).map_err(|e| e.to_string())?;
                for pixel in row.chunks_exact_mut(4) {
                    pixel.swap(0, 2);
                }
                Ok::<(), String>(())
            });
        let _ = GlobalUnlock(mem);
        let result = result.and_then(|_| {
            for delay in [0, 10, 20, 40, 80, 160, 320] {
                std::thread::sleep(std::time::Duration::from_millis(delay));
                if OpenClipboard(main_owner()).is_ok() {
                    let transfer =
                        EmptyClipboard().and_then(|_| SetClipboardData(CF_DIB.0 as u32, Some(HANDLE(mem.0))));
                    let _ = CloseClipboard();
                    return transfer.map(|_| true).map_err(|e| e.to_string());
                }
            }
            Err("OpenClipboard".into())
        });
        if result.is_err() {
            let _ = GlobalFree(Some(mem));
        }
        result
    }
}
