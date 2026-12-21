//! AviUtl2 の汎用プラグインで [`cpui::App`] を表示します。

pub use cpui;

mod input;
mod window;

use aviutl2::AnyResult;
use cpui::{Color, Theme};
use raw_window_handle::{HandleError, HasWindowHandle, Win32WindowHandle, WindowHandle};
use std::{num::NonZeroIsize, os::windows::io::AsRawHandle, sync::mpsc, thread};
use windows_sys::Win32::{Foundation::HWND, UI::WindowsAndMessaging::*};

/// プラグイン側で保持し、`register_window_client` に参照を渡して登録するウィンドウです。
pub struct CpuiWindow {
    hwnd: NonZeroIsize,
    thread: Option<thread::JoinHandle<()>>,
}

impl CpuiWindow {
    /// 専用スレッドで `create` を実行し、アプリを構築・描画します。
    /// AviUtl2 の設定初期化後に呼び出してください。
    pub fn new<A: cpui::App>(
        name: &str,
        create: impl FnOnce() -> A + Send + 'static,
    ) -> AnyResult<Self> {
        let title: Vec<_> = name.encode_utf16().chain([0]).collect();
        let theme = aviutl2_theme();
        let (tx, rx) = mpsc::sync_channel(1);
        let thread = thread::Builder::new().name(name.into()).spawn(move || {
            if let Err(err) = window::run(&title, theme, create, &tx) {
                let _ = tx.send(Err(err));
            }
        })?;
        match rx.recv().unwrap_or_else(|err| Err(err.into())) {
            Ok(hwnd) => Ok(Self {
                hwnd,
                thread: Some(thread),
            }),
            Err(err) => {
                let _ = thread.join();
                Err(err)
            }
        }
    }

    /// ウィンドウの再描画を非同期で要求します。
    pub fn request_repaint(&self) -> std::io::Result<()> {
        self.post(window::REPAINT, 0)
    }

    /// AviUtl2 の DPI 設定を適用します。
    /// `register` 完了後、`edit.is_ready()` が `true` のときに呼び出してください。
    pub fn apply_dpi(&self, edit: &aviutl2::generic::EditHandle) -> std::io::Result<()> {
        self.post(window::SCALE, edit.get_high_dpi_ratio().to_bits() as usize)
    }

    fn post(&self, msg: u32, value: usize) -> std::io::Result<()> {
        if unsafe { PostMessageW(self.hwnd.get() as HWND, msg, value, 0) } == 0 {
            return Err(std::io::Error::last_os_error());
        }
        Ok(())
    }
}

impl HasWindowHandle for CpuiWindow {
    fn window_handle(&self) -> Result<WindowHandle<'_>, HandleError> {
        if unsafe { IsWindow(self.hwnd.get() as HWND) } == 0 {
            return Err(HandleError::Unavailable);
        }
        let raw = Win32WindowHandle::new(self.hwnd);
        // The owning thread keeps the window alive until Drop.
        Ok(unsafe { WindowHandle::borrow_raw(raw.into()) })
    }
}

impl Drop for CpuiWindow {
    fn drop(&mut self) {
        let _ = self.post(window::STOP, 0);
        let thread = self.thread.take().unwrap();
        // DestroyWindow can synchronously notify the host while it waits for us.
        unsafe {
            let handle = thread.as_raw_handle();
            let mut msg: MSG = std::mem::zeroed();
            while MsgWaitForMultipleObjectsEx(
                1,
                &handle,
                u32::MAX,
                QS_SENDMESSAGE,
                MWMO_INPUTAVAILABLE,
            ) == 1
            {
                PeekMessageW(&mut msg, std::ptr::null_mut(), 0, 0, PM_QS_SENDMESSAGE);
            }
        }
        let _ = thread.join();
    }
}

/// AviUtl2 の配色設定から CPUI 用のテーマを生成します。
pub fn aviutl2_theme() -> Theme {
    fn color(key: &str) -> Color {
        let (r, g, b) = aviutl2::config::get_color_code(key)
            .unwrap()
            .expect("missing AviUtl2 theme color");
        Color::hex(u32::from_be_bytes([0, r, g, b]))
    }
    let mut theme = Theme::dark().compact();
    theme.background = color("Background");
    theme.foreground = color("Text");
    theme.surface = color("Grouping");
    theme.muted = color("GroupingHover");
    theme.muted_foreground = color("TextDisable");
    theme.border = color("Border");
    theme.border_strong = color("BorderSelect");
    theme.ring = color("BorderFocus");
    theme.accent = color("ButtonBody");
    theme.accent_hover = color("ButtonBodyHover");
    theme.accent_active = color("ButtonBodyPress");
    theme.accent_foreground = theme.foreground;
    theme.secondary = color("GroupingSelect");
    theme.secondary_foreground = theme.foreground;
    theme.selection = color("TextSelect");
    theme.warning = color("LogWarn");
    theme.danger = color("LogError");
    theme
}
