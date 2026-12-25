use std::{ffi::OsString, sync::OnceLock};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW,
    COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use webview2_com::{wait_with_pump, AddScriptToExecuteOnDocumentCreatedCompletedHandler};
use windows::core::{Interface, HSTRING};

const SCRIPT: &str = include_str!("economy.js");

fn requested(arguments: impl IntoIterator<Item = OsString>) -> bool {
    arguments.into_iter().any(|arg| arg == "--economico")
}

pub fn enabled() -> bool {
    static ENABLED: OnceLock<bool> = OnceLock::new();
    *ENABLED.get_or_init(|| requested(std::env::args_os().skip(1)))
}

// Chromium paces drawing at this rate instead of the monitor's; page timers are unaffected.
// `fps == 0` keeps the monitor rate.
pub fn browser_arguments(proxy: Option<&str>, economical: bool, fps: u16) -> String {
    let mut arguments = match proxy {
        Some(proxy) => format!("--proxy-server={proxy}"),
        None => "--no-proxy-server".into(),
    };
    if economical {
        arguments.push_str(" --force-prefers-reduced-motion");
    }
    if fps > 0 {
        arguments.push_str(&format!(" --fake-vsync-rate={fps}"));
    }
    arguments
}

// Unsupported runtimes keep the standard renderer; economy must not prevent login.
pub fn install_visuals(webview: &ICoreWebView2) {
    if !enabled() {
        return;
    }
    let (sender, receiver) = std::sync::mpsc::channel();
    let completed =
        AddScriptToExecuteOnDocumentCreatedCompletedHandler::create(Box::new(move |status, _| {
            let _ = sender.send(status);
            Ok(())
        }));
    if unsafe { webview.AddScriptToExecuteOnDocumentCreated(&HSTRING::from(SCRIPT), &completed) }
        .is_ok()
    {
        let _ = wait_with_pump(receiver);
    }
}

pub fn visibility_changed(webview: &ICoreWebView2, visible: bool) {
    if !enabled() {
        return;
    }
    if let Ok(memory) = webview.cast::<ICoreWebView2_19>() {
        // LOW may page memory to disk. Restore NORMAL before showing a panel.
        let target = if visible {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL
        } else {
            COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW
        };
        let _ = unsafe { memory.SetMemoryUsageTargetLevel(target) };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn economy_requires_an_explicit_exact_argument() {
        assert!(!requested(Vec::<OsString>::new()));
        assert!(!requested(["--economico=false".into(), "economico".into()]));
        assert!(requested(["--economico".into()]));
    }

    #[test]
    fn economy_preserves_direct_and_proxy_routes() {
        assert_eq!(browser_arguments(None, false, 0), "--no-proxy-server");
        assert_eq!(
            browser_arguments(Some("socks5://localhost:1080"), true, 0),
            "--proxy-server=socks5://localhost:1080 --force-prefers-reduced-motion"
        );
        assert_eq!(
            browser_arguments(None, true, 30),
            "--no-proxy-server --force-prefers-reduced-motion --fake-vsync-rate=30"
        );
    }
}
