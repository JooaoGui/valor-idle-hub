use crate::{
    chests,
    showcase::{self, Art},
    status::{self, Status},
    AppResult,
};
use std::{env, io, path::PathBuf, rc::Rc, str::FromStr, sync::mpsc};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    CreateCoreWebView2EnvironmentWithOptions, ICoreWebView2, ICoreWebView2Controller,
    ICoreWebView2Controller2, ICoreWebView2Environment, ICoreWebView2EnvironmentOptions,
    ICoreWebView2Profile2, ICoreWebView2_13, ICoreWebView2_8, COREWEBVIEW2_COLOR,
    COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN,
};
use webview2_com::{
    wait_with_pump, AcceleratorKeyPressedEventHandler, ClearBrowsingDataCompletedHandler,
    CoTaskMemPWSTR, CoreWebView2EnvironmentOptions, CreateCoreWebView2ControllerCompletedHandler,
    CreateCoreWebView2EnvironmentCompletedHandler, ExecuteScriptCompletedHandler,
    NavigationCompletedEventHandler, NavigationStartingEventHandler, SourceChangedEventHandler,
};
use windows::core::{w, Interface, Result, HSTRING, PCWSTR, PWSTR};
use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM, RECT, WPARAM};
use windows::Win32::System::Com::CoWaitForMultipleHandles;
use windows::Win32::System::Threading::{OpenProcess, PROCESS_SYNCHRONIZE};
use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, SetWindowTextW};

pub const GAME_URL: &str = "https://valoridle.com.br/";

#[cfg(feature = "diagnostico")]
mod diagnostico {
    use super::*;
    use std::{fs::OpenOptions, io::Write, time::SystemTime};
    use webview2_com::Microsoft::Web::WebView2::Win32::ICoreWebView2_2;
    use webview2_com::WebResourceResponseReceivedEventHandler;

    pub fn attach(
        controller: &ICoreWebView2Controller,
        environment: &ICoreWebView2Environment,
        account: usize,
    ) -> AppResult<()> {
        let folder = PathBuf::from(
            env::var_os("LOCALAPPDATA")
                .ok_or_else(|| io::Error::other("LOCALAPPDATA indisponível para o diagnóstico"))?,
        )
        .join("ValorIdleHub");
        let mut log = OpenOptions::new()
            .create(true)
            .append(true)
            .open(folder.join("diagnostico.txt"))?;
        unsafe {
            let mut version = PWSTR::null();
            environment.BrowserVersionString(&mut version)?;
            writeln!(
                log,
                "Painel {} | WebView2 {}",
                account,
                CoTaskMemPWSTR::from(version)
            )?;
            let webview = controller.CoreWebView2()?.cast::<ICoreWebView2_2>()?;
            let mut token = 0;
            webview.add_WebResourceResponseReceived(
                &WebResourceResponseReceivedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut status = 0;
                        args.Response()?.StatusCode(&mut status)?;
                        if status >= 400 {
                            let seconds = SystemTime::UNIX_EPOCH
                                .elapsed()
                                .unwrap_or_default()
                                .as_secs();
                            let _ =
                                writeln!(&log, "{seconds} | Painel {} | HTTP {status}", account);
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
        }
        Ok(())
    }
}

pub struct Panel(
    ICoreWebView2Controller,
    Rc<chests::Reading>,
    Rc<status::Raw>,
);

impl Panel {
    pub fn open(window: HWND, account: usize, proxy: Option<&str>, fps: u16) -> AppResult<Self> {
        let environment = create_environment(account, proxy, fps)?;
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
        if let Ok(colors) = controller.cast::<ICoreWebView2Controller2>() {
            unsafe {
                let _ = colors.SetDefaultBackgroundColor(COREWEBVIEW2_COLOR {
                    A: 255,
                    ..Default::default()
                });
            }
        }
        #[cfg(feature = "diagnostico")]
        diagnostico::attach(&controller, &environment, account)?;
        let webview = unsafe { controller.CoreWebView2()? };
        crate::economy::install_visuals(&webview);
        crate::extension::install(&webview);
        Ok(Self(controller, Rc::default(), Rc::default()))
    }

    pub fn close_for_route_change(self) -> Result<()> {
        let mut pid = 0;
        unsafe {
            self.0.CoreWebView2()?.BrowserProcessId(&mut pid)?;
            let process = OpenProcess(PROCESS_SYNCHRONIZE, false, pid)?;
            drop(self);
            // A pasta permanece vinculada às opções antigas até o processo sair.
            let result = CoWaitForMultipleHandles(0, 8000, &[process]);
            let _ = CloseHandle(process);
            result.map(|_| ())
        }
    }

    pub fn show(&self, bounds: Option<RECT>) -> Result<()> {
        unsafe {
            if crate::economy::enabled() {
                if let Ok(webview) = self.0.CoreWebView2() {
                    crate::economy::visibility_changed(&webview, bounds.is_some());
                }
            }
            // Keep background documents rendering; hiding the controller pauses RAF.
            // Place unselected panels outside the client area without changing the page.
            let presentation = bounds.unwrap_or(RECT {
                left: -4096,
                top: -4096,
                right: -3072,
                bottom: -3328,
            });
            self.0.SetBounds(presentation)?;
            self.0.NotifyParentWindowPositionChanged()?;
            self.0.SetIsVisible(true)
        }
    }

    pub fn observe(&self, window: HWND, address: HWND) -> Result<()> {
        unsafe {
            let webview = self.0.CoreWebView2()?;
            webview.Settings()?.SetIsZoomControlEnabled(false)?;
            let mut token = 0;
            let reading = Rc::clone(&self.1);
            let status = Rc::clone(&self.2);
            webview.add_NavigationStarting(
                &NavigationStartingEventHandler::create(Box::new(move |_, _| {
                    reading.invalidate();
                    status.invalidate();
                    SetWindowTextW(address, w!("Carregando…"))
                })),
                &mut token,
            )?;
            webview.add_NavigationCompleted(
                &NavigationCompletedEventHandler::create(Box::new(move |webview, args| {
                    if let (Some(webview), Some(args)) = (webview, args) {
                        let mut success = Default::default();
                        args.IsSuccess(&mut success)?;
                        if success.as_bool() {
                            show_source(&webview, address)?;
                        } else {
                            let mut error = Default::default();
                            args.WebErrorStatus(&mut error)?;
                            let text = HSTRING::from(format!("Falha de navegação ({})", error.0));
                            SetWindowTextW(address, &text)?;
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            webview.add_SourceChanged(
                &SourceChangedEventHandler::create(Box::new(move |webview, args| {
                    if let (Some(webview), Some(args)) = (webview, args) {
                        let mut new_document = Default::default();
                        args.IsNewDocument(&mut new_document)?;
                        if !new_document.as_bool() {
                            show_source(&webview, address)?;
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )?;
            self.0.add_AcceleratorKeyPressed(
                &AcceleratorKeyPressedEventHandler::create(Box::new(move |_, args| {
                    if let Some(args) = args {
                        let mut kind = Default::default();
                        let mut key = 0;
                        args.KeyEventKind(&mut kind)?;
                        args.VirtualKey(&mut key)?;
                        if kind == COREWEBVIEW2_KEY_EVENT_KIND_KEY_DOWN
                            && key == 0x1b
                            && crate::is_focused()
                        {
                            args.SetHandled(true)?;
                            PostMessageW(
                                Some(window),
                                crate::ui::EXIT_FOCUS,
                                WPARAM(0),
                                LPARAM(0),
                            )?;
                        }
                    }
                    Ok(())
                })),
                &mut token,
            )
        }
    }

    pub fn chest_counts(&self) -> Option<chests::Counts> {
        self.1
            .counts
            .get()
            .or_else(|| self.status().map(|status| status.chest_counts()))
    }

    pub fn status(&self) -> Option<Status> {
        self.2.counts.get().map(Status::from)
    }

    /// Opens or closes the extension window through its own button.
    pub fn toggle_optimizer(&self, address: HWND) -> Result<()> {
        let completed = ExecuteScriptCompletedHandler::create(Box::new(move |_, value| {
            if value != "true" {
                let text =
                    w!("O Otimizador ainda não carregou nesta conta. Recarregue e tente de novo.");
                unsafe { SetWindowTextW(address, text)? };
            }
            Ok(())
        }));
        let script = w!("(() => { const b = document.getElementById('vo-otimizador-btn'); b?.click(); return !!b; })()");
        unsafe { self.0.CoreWebView2()?.ExecuteScript(script, &completed) }
    }

    fn on_game(webview: &ICoreWebView2) -> Result<bool> {
        let mut source = PWSTR::null();
        unsafe { webview.Source(&mut source)? };
        Ok(CoTaskMemPWSTR::from(source)
            .to_string()
            .starts_with(GAME_URL))
    }

    /// Presses the game's own "Economia" button when it is not in the wanted state.
    pub fn set_game_economy(&self, on: bool) -> Result<()> {
        let webview = unsafe { self.0.CoreWebView2()? };
        if !Self::on_game(&webview)? {
            return Ok(());
        }
        let script = format!(
            "(() => {{ const b = document.querySelector('#hudEco'); \
             if (b && b.classList.contains('on') !== {on}) b.click(); }})()"
        );
        let completed = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
        unsafe { webview.ExecuteScript(&HSTRING::from(script), &completed) }
    }

    /// Fills the economy screen, or restores the game's own when `art` is `None`.
    pub fn show_economy(&self, art: Option<&Rc<Art>>) -> Result<()> {
        let webview = unsafe { self.0.CoreWebView2()? };
        if !Self::on_game(&webview)? {
            return Ok(());
        }
        let data = match (art, self.status()) {
            (Some(art), Some(status)) => status.showcase(art.version),
            // Without a reading (logged out, for example) old numbers must not stay on screen.
            _ => "null".into(),
        };
        let page = webview.clone();
        let art = art.cloned();
        let completed = ExecuteScriptCompletedHandler::create(Box::new(move |_, value| {
            let (true, Some(art)) = (value == "true", &art) else {
                return Ok(());
            };
            let script = format!(
                "(() => {{ const c = document.getElementById('valor-hub-economia'); \
                 if (c?.dataset.art === '{}') c.querySelector('img').src = '{}'; }})()",
                art.version, art.uri
            );
            let done = ExecuteScriptCompletedHandler::create(Box::new(|_, _| Ok(())));
            unsafe { page.ExecuteScript(&HSTRING::from(script), &done) }
        }));
        let script = format!("{}({data})", showcase::SCRIPT.trim_end());
        unsafe { webview.ExecuteScript(&HSTRING::from(script), &completed) }
    }

    pub fn read_chests(&self) -> Result<()> {
        self.read(&self.1, chests::SCRIPT)
    }

    pub fn read_status(&self) -> Result<()> {
        self.read(&self.2, status::SCRIPT)
    }

    fn read<V: Copy + FromStr + 'static, const N: usize>(
        &self,
        target: &Rc<chests::Reading<V, N>>,
        script: &str,
    ) -> Result<()> {
        let webview = unsafe { self.0.CoreWebView2()? };
        if !Self::on_game(&webview)? {
            target.invalidate();
            return Ok(());
        }
        let Some(generation) = target.start() else {
            return Ok(());
        };
        let reading = Rc::clone(target);
        let completed = ExecuteScriptCompletedHandler::create(Box::new(move |status, value| {
            reading.finish(generation, status.is_ok().then_some(value.as_str()));
            Ok(())
        }));
        let result = unsafe { webview.ExecuteScript(&HSTRING::from(script), &completed) };
        if result.is_err() {
            target.finish(generation, None);
        }
        result
    }

    pub fn game(&self) -> Result<()> {
        unsafe { self.0.CoreWebView2()?.Navigate(&HSTRING::from(GAME_URL)) }
    }

    pub fn reload(&self) -> Result<()> {
        unsafe { self.0.CoreWebView2()?.Reload() }
    }

    pub fn history(&self, forward: bool) -> Result<()> {
        unsafe {
            let webview = self.0.CoreWebView2()?;
            let mut available = Default::default();
            if forward {
                webview.CanGoForward(&mut available)?;
                if available.as_bool() {
                    webview.GoForward()?;
                }
            } else {
                webview.CanGoBack(&mut available)?;
                if available.as_bool() {
                    webview.GoBack()?;
                }
            }
            Ok(())
        }
    }

    pub fn set_zoom(&self, percent: u16) -> Result<()> {
        unsafe { self.0.SetZoomFactor(f64::from(percent) / 100.0) }
    }

    pub fn set_muted(&self, muted: bool) -> Result<()> {
        unsafe {
            self.0
                .CoreWebView2()?
                .cast::<ICoreWebView2_8>()?
                .SetIsMuted(muted)
        }
    }

    pub fn clear_session(&self, address: HWND) -> Result<()> {
        self.1.invalidate();
        self.2.invalidate();
        unsafe {
            let webview = self.0.CoreWebView2()?;
            let profile = webview.cast::<ICoreWebView2_13>()?.Profile()?;
            let on_cleared = ClearBrowsingDataCompletedHandler::create(Box::new(move |result| {
                if result.is_ok() {
                    webview.Navigate(&HSTRING::from(GAME_URL))
                } else {
                    SetWindowTextW(address, w!("Falha ao limpar a sessão"))
                }
            }));
            profile
                .cast::<ICoreWebView2Profile2>()?
                .ClearBrowsingDataAll(&on_cleared)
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

fn show_source(webview: &ICoreWebView2, address: HWND) -> Result<()> {
    unsafe {
        let mut source = PWSTR::null();
        webview.Source(&mut source)?;
        let source = CoTaskMemPWSTR::from(source);
        SetWindowTextW(address, &HSTRING::from(source.to_string()))
    }
}

pub fn data_root() -> AppResult<PathBuf> {
    let local_data = env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::other("A variável LOCALAPPDATA não está definida."))?;
    Ok(PathBuf::from(local_data).join("ValorIdleHub"))
}

fn create_environment(
    account: usize,
    proxy: Option<&str>,
    fps: u16,
) -> AppResult<ICoreWebView2Environment> {
    let profile_dir = data_root()?.join(format!("conta-{account}"));
    std::fs::create_dir_all(&profile_dir)?;
    let profile_dir = HSTRING::from(profile_dir.as_os_str());
    let (sender, receiver) = mpsc::channel();
    let completed = CreateCoreWebView2EnvironmentCompletedHandler::create(Box::new(
        move |status, environment| {
            let _ = sender.send(status.map(|()| environment));
            Ok(())
        },
    ));
    let options = CoreWebView2EnvironmentOptions::default();
    let arguments = crate::economy::browser_arguments(proxy, crate::economy::enabled(), fps);
    unsafe {
        options.set_additional_browser_arguments(arguments);
        options.set_are_browser_extensions_enabled(crate::extension::folder().is_some());
        CreateCoreWebView2EnvironmentWithOptions(
            PCWSTR::null(),
            &profile_dir,
            &ICoreWebView2EnvironmentOptions::from(options),
            &completed,
        )?;
    }
    let environment = wait_with_pump(receiver)??
        .ok_or_else(|| io::Error::other("O runtime WebView2 não retornou um ambiente."))?;
    Ok(environment)
}
