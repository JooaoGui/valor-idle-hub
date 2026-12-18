use crate::AppResult;
use std::{env, io, path::PathBuf, sync::mpsc};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Controller, ICoreWebView2Environment,
};
use webview2_com::{
    wait_with_pump, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, NavigationCompletedEventHandler,
};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::{GetClientRect, SetWindowTextW};

pub struct Panel(ICoreWebView2Controller);

impl Panel {
    pub fn open(window: HWND) -> AppResult<Self> {
        let environment = create_environment()?;
        let (sender, receiver) = mpsc::channel();
        let completed = CreateCoreWebView2ControllerCompletedHandler::create(Box::new(
            move |status, controller| {
                let _ = sender.send(status.map(|()| controller));
                Ok(())
            },
        ));
        unsafe { environment.CreateCoreWebView2Controller(window, &completed)? };
        let controller = wait_with_pump(receiver)??
            .ok_or_else(|| io::Error::other("O WebView2 não retornou um controlador."))?;
        let panel = Self(controller);

        fit_controller(&panel.0, window)?;
        unsafe {
            panel.0.SetIsVisible(true)?;
            let webview = panel.0.CoreWebView2()?;
            let navigation = NavigationCompletedEventHandler::create(Box::new(move |_, args| {
                if let Some(args) = args {
                    let mut success = Default::default();
                    args.IsSuccess(&mut success)?;
                    if success.as_bool() {
                        SetWindowTextW(window, w!("Valor Idle Hub | Conta 1"))?;
                    } else {
                        let mut status = Default::default();
                        args.WebErrorStatus(&mut status)?;
                        let title = HSTRING::from(format!(
                            "Valor Idle Hub | Conta 1 | Falha de navegação ({})",
                            status.0
                        ));
                        SetWindowTextW(window, &title)?;
                    }
                }
                Ok(())
            }));
            let mut token = 0;
            webview.add_NavigationCompleted(&navigation, &mut token)?;
            webview.Navigate(w!("https://valoridle.com.br/"))?;
        }
        Ok(panel)
    }

    pub fn controller(&self) -> ICoreWebView2Controller {
        self.0.clone()
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.Close();
        }
    }
}

fn create_environment() -> AppResult<ICoreWebView2Environment> {
    let local_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::other("A variável LOCALAPPDATA não está definida."))?;
    let profile_dir = PathBuf::from(local_data)
        .join("ValorIdleHub")
        .join("conta-1");
    std::fs::create_dir_all(&profile_dir)?;
    let profile_dir = HSTRING::from(profile_dir.as_os_str());
    let (sender, receiver) = mpsc::channel();
    let completed = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |status, environment| {
            let _ = sender.send(status.map(|()| environment));
            Ok(())
        },
    ));
    unsafe {
        CreateCoreWebView2EnvironmentWithOptions(PCWSTR::null(), &profile_dir, None, &completed)?;
    }
    let environment = wait_with_pump(receiver)??
        .ok_or_else(|| io::Error::other("O runtime WebView2 não retornou um ambiente."))?;
    Ok(environment)
}

pub fn fit_controller(controller: &ICoreWebView2Controller, window: HWND) -> Result<()> {
    let mut bounds = RECT::default();
    unsafe {
        GetClientRect(window, &mut bounds)?;
        controller.SetBounds(bounds)?;
        controller.NotifyParentWindowPositionChanged()
    }
}
