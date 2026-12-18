#![windows_subsystem = "windows"]

mod layout;
mod webview;

use std::cell::RefCell;
use std::rc::Rc;
use windows::core::{w, Error, Result, HSTRING};
use windows::Win32::Foundation::{HINSTANCE, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::Com::{CoInitializeEx, CoUninitialize, COINIT_APARTMENTTHREADED};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW, LoadCursorW,
    MessageBoxW, PostQuitMessage, RegisterClassW, ShowWindow, TranslateMessage, CW_USEDEFAULT,
    IDC_ARROW, MB_ICONERROR, MSG, SW_SHOWMAXIMIZED, WM_DESTROY, WM_MOVE, WM_SIZE, WNDCLASSW,
    WS_CLIPCHILDREN, WS_OVERLAPPEDWINDOW,
};

type AppResult<T> = std::result::Result<T, Box<dyn std::error::Error>>;

thread_local! {
    static PANELS: RefCell<Option<Rc<[webview::Panel]>>> = const { RefCell::new(None) };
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
        let panels = (1..=layout::ACCOUNT_COUNT)
            .map(|account| webview::Panel::open(window, account))
            .collect::<AppResult<Vec<_>>>()?;
        layout::arrange(window, &panels)?;
        let _ = PANELS.with(|current| current.replace(Some(Rc::from(panels))));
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
        let class = WNDCLASSW {
            hInstance: instance,
            lpszClassName: class_name,
            lpfnWndProc: Some(window_proc),
            hCursor: LoadCursorW(None, IDC_ARROW)?,
            ..Default::default()
        };
        if RegisterClassW(&class) == 0 {
            return Err(Error::from_thread());
        }
        CreateWindowExW(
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
        )
    }
}

fn message_loop() -> Result<()> {
    let mut message = MSG::default();
    loop {
        unsafe {
            match GetMessageW(&mut message, None, 0, 0).0 {
                -1 => return Err(Error::from_thread()),
                0 => return Ok(()),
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
    match message {
        WM_SIZE | WM_MOVE => {
            if let Some(panels) = PANELS.with(|current| current.borrow().clone()) {
                let _ = layout::arrange(window, &panels);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            drop(PANELS.with(|current| current.take()));
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(window, message, wparam, lparam) },
    }
}
