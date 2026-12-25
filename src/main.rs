#![windows_subsystem = "windows"]

mod chests;
mod economy;
mod extension;
mod layout;
mod showcase;
mod status;
mod theme;
mod ui;
mod webview;

use std::cell::RefCell;
use std::rc::Rc;
use windows::core::{w, Error, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, LoadCursorW,
    LoadIconW, MessageBoxW, PostQuitMessage, RegisterClassW, SetTimer, ShowWindow,
    TranslateMessage, CW_USEDEFAULT, IDC_ARROW, MB_ICONERROR, MINMAXINFO, MSG, SIZE_MINIMIZED,
    SW_SHOWMAXIMIZED, WM_CLOSE, WM_COMMAND, WM_DESTROY, WM_GETMINMAXINFO, WM_KEYDOWN, WM_MOVE,
    WM_SIZE, WM_TIMER, WNDCLASSW, WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};

type AppResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

thread_local! {
    static HUB: RefCell<Option<Rc<ui::Hub>>> = const { RefCell::new(None) };
}

fn current_hub() -> Option<Rc<ui::Hub>> {
    HUB.with(|current| current.borrow().clone())
}

fn is_focused() -> bool {
    current_hub().is_some_and(|hub| hub.is_focused())
}

fn main() {
    if let Err(error) = run() {
        let message = HSTRING::from(format!("Falha ao abrir o Valor Idle Hub.\n\n{error}"));
        unsafe {
            MessageBoxW(None, &message, w!("Valor Idle Hub"), MB_ICONERROR);
        }
        std::process::exit(1);
    }
}

fn run() -> AppResult<()> {
    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
    let result = run_window();
    unsafe { CoUninitialize() };
    result
}

fn run_window() -> AppResult<()> {
    let window = create_window()?;
    let result = (|| -> AppResult<()> {
        let hub = Rc::new(ui::Hub::open(window)?);
        hub.arrange()?;
        if unsafe { SetTimer(Some(window), ui::CHEST_TIMER, 2500, None) } == 0 {
            return Err(Error::from_thread().into());
        }
        let _ = HUB.with(|current| current.replace(Some(hub)));
        unsafe {
            let _ = ShowWindow(window, SW_SHOWMAXIMIZED);
        }
        message_loop()?;
        Ok(())
    })();
    if result.is_err() {
        unsafe {
            let _ = DestroyWindow(window);
        }
    }
    result
}

fn create_window() -> Result<HWND> {
    let class_name = w!("ValorIdleHub");
    unsafe {
        let instance = HINSTANCE(GetModuleHandleW(None)?.0);
        let icon = LoadIconW(Some(instance), PCWSTR(1 as *const u16))
            .or_else(|_| LoadIconW(None, PCWSTR(32512 as *const u16)))?;
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: class_name,
            lpfnWndProc: Some(window_proc),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            hIcon: icon,
            hbrBackground: theme::background(),
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_thread());
        }
        let window = CreateWindowExW(
            Default::default(),
            class_name,
            w!("Valor Idle Hub | 4 contas"),
            WS_OVERLAPPEDWINDOW | WS_CLIPCHILDREN,
            CW_USEDEFAULT,
            CW_USEDEFAULT,
            1120,
            800,
            None,
            None,
            Some(instance),
            None,
        )?;
        theme::caption(window);
        Ok(window)
    }
}

fn message_loop() -> Result<()> {
    let mut message = MSG::default();
    loop {
        unsafe {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(Error::from_thread()),
                0 => return Ok(()),
                _ if message.message == WM_KEYDOWN && message.wParam.0 == 0x1b && is_focused() => {
                    if let Some(hub) = current_hub() {
                        let _ = hub.exit_focus();
                    }
                }
                _ => {
                    let _ = TranslateMessage(&message);
                    DispatchMessageW(&message);
                }
            }
        }
    }
}

extern "system" fn window_proc(
    window: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    if let Some(result) = theme::message(message, wparam, lparam) {
        return result;
    }
    match message {
        WM_CLOSE if current_hub().is_some_and(|hub| hub.changing_route()) => LRESULT(0),
        WM_TIMER if wparam.0 == ui::CHEST_TIMER => {
            if let Some(hub) = current_hub() {
                hub.refresh();
            }
            LRESULT(0)
        }
        WM_SIZE | WM_MOVE => {
            if message != WM_SIZE || wparam.0 != SIZE_MINIMIZED as usize {
                if let Some(hub) = current_hub() {
                    let _ = hub.arrange();
                }
            }
            LRESULT(0)
        }
        WM_COMMAND => {
            if let Some(hub) = current_hub() {
                if let Err(error) = hub.command(wparam.0 as u16, (wparam.0 >> 16) as u16) {
                    let message = HSTRING::from(error.to_string());
                    unsafe {
                        MessageBoxW(Some(window), &message, w!("Valor Idle Hub"), MB_ICONERROR);
                    }
                }
            }
            LRESULT(0)
        }
        ui::EXIT_FOCUS => {
            if let Some(hub) = current_hub() {
                let _ = hub.exit_focus();
            }
            LRESULT(0)
        }
        WM_GETMINMAXINFO => {
            let info = unsafe { &mut *(lparam.0 as *mut MINMAXINFO) };
            info.ptMinTrackSize.x = 680;
            info.ptMinTrackSize.y = 540;
            LRESULT(0)
        }
        WM_DESTROY => {
            drop(HUB.with(|current| current.take()));
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}
