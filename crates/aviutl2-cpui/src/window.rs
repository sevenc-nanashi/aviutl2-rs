use crate::input::Events;
use aviutl2::AnyResult;
use cpui::{App, Context, Offscreen, Theme, Waker};
use std::{
    cell::RefCell,
    io,
    mem::{size_of, zeroed},
    num::NonZeroIsize,
    panic::{AssertUnwindSafe, catch_unwind},
    ptr::{null, null_mut},
    sync::mpsc::SyncSender,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::*,
    Graphics::Gdi::*,
    System::LibraryLoader::*,
    UI::{HiDpi::GetDpiForWindow, Input::Ime::*, WindowsAndMessaging::*},
};

pub const REPAINT: u32 = WM_APP + 1;
pub const SCALE: u32 = WM_APP + 2;
pub const STOP: u32 = WM_APP + 3;

type Handler = Box<dyn FnMut(HWND, u32, WPARAM, LPARAM) -> bool>;
thread_local! {
    // One UI thread per window. Win32 can re-enter the procedure during input handling.
    static HANDLER: RefCell<Option<Handler>> = const { RefCell::new(None) };
}

unsafe extern "system" fn procedure(hwnd: HWND, msg: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    unsafe {
        match msg {
            STOP | WM_DESTROY => {
                PostQuitMessage(0);
                return 0;
            }
            WM_ERASEBKGND => return 1,
            WM_IME_SETCONTEXT => {
                // CPUI draws the preedit; Windows still owns the candidate list.
                return DefWindowProcW(hwnd, msg, w, l & !(ISC_SHOWUICOMPOSITIONWINDOW as isize));
            }
            WM_SIZE | REPAINT => {
                InvalidateRect(hwnd, null(), 0);
                return 0;
            }
            WM_CONTEXTMENU | WM_RBUTTONUP => {
                let parent = GetParent(hwnd);
                if !parent.is_null() {
                    let mut point = POINT {
                        x: l as i16 as i32,
                        y: (l >> 16) as i16 as i32,
                    };
                    if msg == WM_RBUTTONUP {
                        ClientToScreen(hwnd, &mut point);
                    }
                    let pos = (point.y as isize) << 16 | point.x as u16 as isize;
                    PostMessageW(parent, WM_CONTEXTMENU, hwnd as usize, pos);
                }
                return 0;
            }
            _ => {}
        }
        let result = catch_unwind(AssertUnwindSafe(|| {
            HANDLER.with(|cell| {
                let Ok(mut handler) = cell.try_borrow_mut() else {
                    return false;
                };
                handler.as_mut().is_some_and(|f| f(hwnd, msg, w, l))
            })
        }));
        match result {
            Ok(true) if msg == WM_IME_ENDCOMPOSITION => DefWindowProcW(hwnd, msg, w, l),
            Ok(true) => isize::from(msg == WM_SETCURSOR),
            Ok(false) => DefWindowProcW(hwnd, msg, w, l),
            Err(_) => {
                PostQuitMessage(1);
                0
            }
        }
    }
}

unsafe fn position_ime(hwnd: HWND, area: cpui::Rect, scale: f32) {
    let px = |value: f32| (value * scale).round() as i32;
    let caret = RECT {
        left: px(area.x),
        top: px(area.y),
        right: px(area.x + area.w),
        bottom: px(area.y + area.h),
    };
    unsafe {
        let imc = ImmGetContext(hwnd);
        if imc.is_null() {
            return;
        }
        ImmSetCompositionWindow(
            imc,
            &COMPOSITIONFORM {
                dwStyle: CFS_POINT,
                ptCurrentPos: POINT {
                    x: caret.left,
                    y: caret.top,
                },
                rcArea: RECT::default(),
            },
        );
        ImmSetCandidateWindow(
            imc,
            &CANDIDATEFORM {
                dwIndex: 0,
                dwStyle: CFS_EXCLUDE,
                ptCurrentPos: POINT {
                    x: caret.left,
                    y: caret.bottom,
                },
                rcArea: caret,
            },
        );
        ImmReleaseContext(hwnd, imc);
    }
}

pub fn run<A: App>(
    title: &[u16],
    theme: Theme,
    create: impl FnOnce() -> A,
    ready: &SyncSender<AnyResult<NonZeroIsize>>,
) -> AnyResult<()> {
    let mut app = create();
    let mut context = Context::new(theme);
    let mut events = Events::default();
    // CPUI's global paint workers would outlive the plugin DLL.
    let mut target = Offscreen::new(1., 1., 1.)?.with_threads(1);
    let mut size = (1, 1, 1.);
    unsafe {
        let mut module = null_mut();
        if GetModuleHandleExW(
            GET_MODULE_HANDLE_EX_FLAG_FROM_ADDRESS | GET_MODULE_HANDLE_EX_FLAG_UNCHANGED_REFCOUNT,
            procedure as *const () as _,
            &mut module,
        ) == 0
        {
            return Err(io::Error::last_os_error().into());
        }
        let class: Vec<_> = format!("aviutl2-cpui-{:p}\0", ready)
            .encode_utf16()
            .collect();
        let wc = WNDCLASSW {
            lpfnWndProc: Some(procedure),
            hInstance: module,
            lpszClassName: class.as_ptr(),
            ..zeroed()
        };
        if RegisterClassW(&wc) == 0 {
            return Err(io::Error::last_os_error().into());
        }
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW,
            class.as_ptr(),
            title.as_ptr(),
            WS_POPUP,
            0,
            0,
            400,
            300,
            null_mut(),
            null_mut(),
            module,
            null(),
        );
        let Some(id) = NonZeroIsize::new(hwnd as isize) else {
            let err = io::Error::last_os_error();
            UnregisterClassW(class.as_ptr(), module);
            return Err(err.into());
        };
        let mut scale = GetDpiForWindow(hwnd) as f32 / 96.;
        context.set_waker(Waker::new(move || {
            PostMessageW(id.get() as HWND, REPAINT, 0, 0);
        }));
        HANDLER.set(Some(Box::new(move |hwnd, msg, w, l| {
            match msg {
                WM_PAINT => {
                    let mut paint: PAINTSTRUCT = zeroed();
                    let dc = BeginPaint(hwnd, &mut paint);
                    let mut rect: RECT = zeroed();
                    GetClientRect(hwnd, &mut rect);
                    let (width, height) = (rect.right, rect.bottom);
                    if width > 0 && height > 0 {
                        if size != (width, height, scale) {
                            target =
                                Offscreen::new(width as f32 / scale, height as f32 / scale, scale)
                                    .expect("CPUI render target")
                                    .with_threads(1);
                            size = (width, height, scale);
                        }
                        let output = context.frame(&mut target, &mut app);
                        events.ime = output.ime;
                        if !output.ime {
                            context.input.preedit.clear();
                            context.input.preedit_cursor = None;
                        }
                        if let Some(area) = output.ime_area {
                            position_ime(hwnd, area, scale * context.zoom());
                        }
                        events.cursor = output.cursor;
                        if let Some(text) = output.clipboard {
                            let _ = clipboard_win::set_clipboard_string(&text);
                        }
                        let frame = target.snapshot();
                        let mut info: BITMAPINFO = zeroed();
                        info.bmiHeader = BITMAPINFOHEADER {
                            biSize: size_of::<BITMAPINFOHEADER>() as _,
                            biWidth: frame.width as _,
                            biHeight: -(frame.height as i32),
                            biPlanes: 1,
                            biBitCount: 32,
                            biCompression: BI_RGB,
                            ..zeroed()
                        };
                        StretchDIBits(
                            dc,
                            0,
                            0,
                            width,
                            height,
                            0,
                            0,
                            frame.width as _,
                            frame.height as _,
                            frame.pixels.as_ptr().cast(),
                            &info,
                            DIB_RGB_COLORS,
                            SRCCOPY,
                        );
                        KillTimer(hwnd, 1);
                        if output.repaint || !output.drawn {
                            SetTimer(hwnd, 1, 16, None);
                        } else if let Some(wake) = output.wake {
                            SetTimer(
                                hwnd,
                                1,
                                wake.saturating_duration_since(Instant::now())
                                    .as_millis()
                                    .clamp(1, i32::MAX as u128)
                                    as u32,
                                None,
                            );
                        }
                    }
                    EndPaint(hwnd, &paint);
                    return true;
                }
                WM_TIMER if w == 1 => {
                    KillTimer(hwnd, 1);
                }
                SCALE => {
                    let requested = f32::from_bits(w as u32);
                    if !requested.is_finite() || requested <= 0.0 {
                        return false;
                    }
                    scale = requested;
                }
                WM_DPICHANGED | WM_DPICHANGED_AFTERPARENT => {
                    scale = GetDpiForWindow(hwnd) as f32 / 96.
                }
                _ => {
                    if !events.handle(hwnd, msg, w, l, scale, &mut context.input) {
                        return false;
                    }
                }
            }
            if msg != WM_SETCURSOR {
                InvalidateRect(hwnd, null(), 0);
            }
            true
        })));
        if ready.send(Ok(id)).is_ok() {
            let mut msg: MSG = zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
                // Deliver each edge before a queued release can overwrite it.
                if matches!(
                    msg.message,
                    WM_LBUTTONDOWN | WM_LBUTTONUP | WM_KEYDOWN | WM_CHAR
                ) {
                    UpdateWindow(hwnd);
                }
            }
        }
        if IsWindow(hwnd) != 0 {
            DestroyWindow(hwnd);
        }
        UnregisterClassW(class.as_ptr(), module);
        HANDLER.set(None);
    }
    Ok(())
}
