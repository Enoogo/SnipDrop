// SPDX-License-Identifier: GPL-3.0-only
//! 文件拖放（OUT-5 / ADR 0062）。Shell 数据对象同时提供 CF_HDROP 与原生文件标识。
//! 复制型目标可能稍后才读取文件。源端永不自行删除或按鼠标位置猜测目录。

use std::path::Path;
use windows::Win32::Foundation::{DRAGDROP_S_CANCEL, DRAGDROP_S_DROP, DRAGDROP_S_USEDEFAULTCURSORS, GlobalFree, S_OK};
use windows::Win32::System::Com::{DVASPECT_CONTENT, FORMATETC, IDataObject, STGMEDIUM, STGMEDIUM_0, TYMED_HGLOBAL};
use windows::Win32::System::DataExchange::RegisterClipboardFormatW;
use windows::Win32::System::Memory::{GMEM_MOVEABLE, GlobalAlloc, GlobalLock, GlobalSize, GlobalUnlock};
use windows::Win32::System::Ole::{DROPEFFECT, DROPEFFECT_NONE, DoDragDrop, IDropSource, IDropSource_Impl};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, DROPEFFECT_MOVE, OleInitialize, OleUninitialize, ReleaseStgMedium};
use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
use windows::Win32::UI::Shell::{
    BHID_DataObject, CFSTR_LOGICALPERFORMEDDROPEFFECT, CFSTR_PREFERREDDROPEFFECT, IShellItem,
    SHCreateItemFromParsingName,
};
use windows::core::{BOOL, HRESULT, implement};
use windows::core::{HSTRING, Result};

struct Ole;
impl Ole {
    fn init() -> Result<Self> {
        unsafe {
            OleInitialize(None)?;
        }
        Ok(Self)
    }
}
impl Drop for Ole {
    fn drop(&mut self) {
        unsafe { OleUninitialize() }
    }
}

fn format(id: u16) -> FORMATETC {
    FORMATETC {
        cfFormat: id,
        dwAspect: DVASPECT_CONTENT.0,
        lindex: -1,
        tymed: TYMED_HGLOBAL.0 as u32,
        ..Default::default()
    }
}

fn data_object(path: &Path, copy: bool) -> Result<IDataObject> {
    let path = std::path::absolute(path)?;
    let path = HSTRING::from(path.as_os_str());
    unsafe {
        let file: IShellItem = SHCreateItemFromParsingName(&path, None)?;
        let data: IDataObject = file.BindToHandler(None, &BHID_DataObject)?;
        let id = RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT);
        if id == 0 {
            return Err(windows::core::Error::from_thread());
        }
        let mem = GlobalAlloc(GMEM_MOVEABLE, size_of::<u32>())?;
        let ptr = GlobalLock(mem).cast::<u32>();
        if ptr.is_null() {
            let err = windows::core::Error::from_thread();
            let _ = GlobalFree(Some(mem));
            return Err(err);
        }
        ptr.write(if copy { DROPEFFECT_COPY.0 } else { DROPEFFECT_MOVE.0 });
        let _ = GlobalUnlock(mem);
        let medium = STGMEDIUM {
            tymed: TYMED_HGLOBAL.0 as u32,
            u: STGMEDIUM_0 { hGlobal: mem },
            ..Default::default()
        };
        if let Err(err) = data.SetData(&format(id as u16), &medium, true) {
            let _ = GlobalFree(Some(mem));
            return Err(err);
        }
        Ok(data)
    }
}

fn read_effect(data: &IDataObject, id: u16) -> Option<u32> {
    unsafe {
        let mut medium = data.GetData(&format(id)).ok()?;
        let mut value = None;
        if medium.tymed == TYMED_HGLOBAL.0 as u32 {
            let mem = medium.u.hGlobal;
            if GlobalSize(mem) >= size_of::<u32>() {
                let p = GlobalLock(mem).cast::<u32>();
                if !p.is_null() {
                    value = Some(p.read());
                    let _ = GlobalUnlock(mem);
                }
            }
        }
        ReleaseStgMedium(&mut medium);
        value
    }
}

#[implement(IDropSource)]
pub(super) struct Source(pub(super) bool);

impl IDropSource_Impl for Source_Impl {
    fn QueryContinueDrag(&self, escape: BOOL, buttons: MODIFIERKEYS_FLAGS) -> HRESULT {
        if !super::motion::continue_ole(escape.as_bool()) || self.0 != super::actions::copy_held() {
            DRAGDROP_S_CANCEL
        } else if !buttons.contains(MK_LBUTTON) {
            DRAGDROP_S_DROP
        } else {
            S_OK
        }
    }
    fn GiveFeedback(&self, _effect: DROPEFFECT) -> HRESULT {
        DRAGDROP_S_USEDEFAULTCURSORS
    }
}

pub(super) fn send(path: &Path, copy: bool) -> Result<bool> {
    let _ole = Ole::init()?;
    let data = data_object(path, copy)?;
    let effects = if copy {
        DROPEFFECT_COPY
    } else {
        DROPEFFECT_MOVE | DROPEFFECT_COPY
    };
    let source: IDropSource = Source(copy).into();
    let mut result = DROPEFFECT_NONE;
    let status = unsafe { DoDragDrop(&data, &source, effects, &mut result) };
    status.ok()?;
    if status != DRAGDROP_S_DROP {
        return Ok(false);
    }
    // 资源管理器完成优化移动时返回值可以是 NONE，实际操作另存于数据对象中。
    let logical = unsafe { RegisterClipboardFormatW(CFSTR_LOGICALPERFORMEDDROPEFFECT) };
    Ok(result.0 & effects.0 != 0
        || read_effect(&data, logical as u16).is_some_and(|e| e & effects.0 != 0)
        || matches!(path.try_exists(), Ok(false)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::System::Ole::CF_HDROP;
    use windows::Win32::UI::Shell::{DragQueryFileW, HDROP};

    /// 在临时目录向真实 Windows Shell 文件夹执行一次拖放，不发送全局鼠标事件。
    #[test]
    #[ignore = "uses the Windows Shell file manager"]
    fn shell_folder_moves_the_original() {
        use windows::Win32::Foundation::POINTL;
        use windows::Win32::System::Ole::IDropTarget;
        use windows::Win32::System::SystemServices::{MK_LBUTTON, MODIFIERKEYS_FLAGS};
        use windows::Win32::UI::Shell::BHID_SFUIObject;
        let _ole = Ole::init().unwrap();
        let parent = std::env::temp_dir().join(format!("snipdrop-shell-test-{}", std::process::id()));
        let folder = parent.join("destination");
        std::fs::create_dir(&parent).unwrap();
        std::fs::create_dir(&folder).unwrap();
        let file = parent.join("shot.png");
        let moved = folder.join("shot.png");
        std::fs::write(&file, b"drop-test").unwrap();
        // 先复制到真实 Shell 文件夹，源文件应可供第二次投放。
        let copy = data_object(&file, true).unwrap();
        unsafe {
            let dir: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(folder.as_os_str()), None).unwrap();
            let target: IDropTarget = dir.BindToHandler(None, &BHID_SFUIObject).unwrap();
            let mut effect = DROPEFFECT_COPY;
            target
                .DragEnter(&copy, MK_LBUTTON, POINTL::default(), &mut effect)
                .unwrap();
            assert_eq!(effect, DROPEFFECT_COPY);
            target
                .Drop(&copy, MODIFIERKEYS_FLAGS(0), POINTL::default(), &mut effect)
                .unwrap();
        }
        for _ in 0..100 {
            if moved.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(file.exists());
        assert_eq!(std::fs::read(&moved).unwrap(), b"drop-test");
        std::fs::remove_file(&moved).unwrap();
        let data = data_object(&file, false).unwrap();
        let mut effect = DROPEFFECT_MOVE | DROPEFFECT_COPY;
        unsafe {
            let dir: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(folder.as_os_str()), None).unwrap();
            let target: IDropTarget = dir.BindToHandler(None, &BHID_SFUIObject).unwrap();
            target
                .DragEnter(&data, MK_LBUTTON, POINTL::default(), &mut effect)
                .unwrap();
            assert_eq!(effect, DROPEFFECT_MOVE);
            effect = DROPEFFECT_MOVE | DROPEFFECT_COPY;
            target
                .Drop(&data, MODIFIERKEYS_FLAGS(0), POINTL::default(), &mut effect)
                .unwrap();
        }
        for _ in 0..100 {
            if moved.exists() && !file.exists() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(25));
        }
        assert!(!file.exists());
        assert_eq!(std::fs::read(&moved).unwrap(), b"drop-test");
        std::fs::remove_file(moved).unwrap();
        std::fs::remove_dir(folder).unwrap();
        std::fs::remove_dir(parent).unwrap();
    }

    #[test]
    fn shell_offers_original_file_and_prefers_move() {
        let _ole = Ole::init().unwrap();
        let path = std::env::temp_dir().join(format!("snipdrop-截图 {}.png", std::process::id()));
        std::fs::write(&path, b"test").unwrap();
        let copy = data_object(&path, true).unwrap();
        let id = unsafe { RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT) };
        assert_eq!(read_effect(&copy, id as u16), Some(DROPEFFECT_COPY.0));
        let data = data_object(&path, false).unwrap();
        unsafe {
            let id = RegisterClipboardFormatW(CFSTR_PREFERREDDROPEFFECT);
            assert_eq!(read_effect(&data, id as u16), Some(DROPEFFECT_MOVE.0));
            let mut medium = data.GetData(&format(CF_HDROP.0)).unwrap();
            let handle = HDROP(medium.u.hGlobal.0);
            let count = DragQueryFileW(handle, u32::MAX, None);
            let mut buf = vec![0; DragQueryFileW(handle, 0, None) as usize + 1];
            let n = DragQueryFileW(handle, 0, Some(&mut buf));
            ReleaseStgMedium(&mut medium);
            assert_eq!(count, 1);
            assert_eq!(String::from_utf16_lossy(&buf[..n as usize]), path.to_string_lossy());
        }
        std::fs::remove_file(path).unwrap();
    }
}
