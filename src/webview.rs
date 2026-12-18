use crate::AppResult;
use std::{env, io, path::PathBuf, sync::mpsc};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2Controller, ICoreWebView2Environment,
};
use webview2_com::{
    wait_with_pump, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler,
};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, RECT};

pub struct Panel(ICoreWebView2Controller);

impl Panel {
    pub fn open(window: HWND, account: usize) -> AppResult<Self> {
        let environment = create_environment(account)?;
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

        unsafe {
            panel.0.SetIsVisible(true)?;
            let webview = panel.0.CoreWebView2()?;
            webview.Navigate(w!("https://valoridle.com.br/"))?;
        }
        Ok(panel)
    }

    pub fn set_bounds(&self, bounds: RECT) -> Result<()> {
        unsafe {
            self.0.SetBounds(bounds)?;
            self.0.NotifyParentWindowPositionChanged()
        }
    }
}

impl Drop for Panel {
    fn drop(&mut self) {
        unsafe {
            let _ = self.0.Close();
        }
    }
}

fn create_environment(account: usize) -> AppResult<ICoreWebView2Environment> {
    let local_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::other("A variável LOCALAPPDATA não está definida."))?;
    let profile_dir = PathBuf::from(local_data)
        .join("ValorIdleHub")
        .join(format!("conta-{account}"));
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
