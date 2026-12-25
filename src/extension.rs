//! Loads the "Otimizador para Valor Idle" extension that the user already installed in Edge or
//! Chrome. The hub ships no copy of it: it is a third-party tool.
use std::{env, fs, io, path::Path, path::PathBuf, sync::OnceLock};
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2, ICoreWebView2Profile7, ICoreWebView2_13,
};
use webview2_com::{wait_with_pump, ProfileAddBrowserExtensionCompletedHandler};
use windows::core::{Interface, HSTRING};

use crate::AppResult;

const ID: &str = "bofnbamnleojaceeaboggidnideieeio";
pub const MISSING: &str = "O Otimizador não foi encontrado.\n\nInstale a extensão \"Otimizador para Valor Idle\" no Edge ou no Chrome deste computador e abra o hub de novo:\n\nhttps://chromewebstore.google.com/detail/otimizador-para-valor-idl/bofnbamnleojaceeaboggidnideieeio";

/// Folder ready to load, prepared once per run.
pub fn folder() -> Option<&'static Path> {
    static FOLDER: OnceLock<Option<PathBuf>> = OnceLock::new();
    FOLDER.get_or_init(|| prepare().ok().flatten()).as_deref()
}

fn prepare() -> AppResult<Option<PathBuf>> {
    let store = crate::webview::data_root()?.join("otimizador");
    let mut found = versions(&store);
    if let Some(local) = env::var_os("LOCALAPPDATA").map(PathBuf::from) {
        for browser in ["Microsoft/Edge/User Data", "Google/Chrome/User Data"] {
            for profile in folders(&local.join(browser)) {
                found.extend(versions(&profile.join("Extensions").join(ID)));
            }
        }
    }
    let Some((version, source)) = found.into_iter().max() else {
        return Ok(None);
    };
    if source.starts_with(&store) {
        return Ok(Some(source));
    }
    let name = version
        .iter()
        .map(u32::to_string)
        .collect::<Vec<_>>()
        .join(".");
    let target = store.join(name);
    if !target.join("manifest.json").is_file() {
        let pending = store.join(format!("{}.tmp", std::process::id()));
        copy(&source, &pending)?;
        fs::rename(&pending, &target)?;
    }
    Ok(Some(target))
}

fn folders(parent: &Path) -> Vec<PathBuf> {
    fs::read_dir(parent)
        .into_iter()
        .flatten()
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| path.is_dir())
        .collect()
}

fn versions(parent: &Path) -> Vec<(Vec<u32>, PathBuf)> {
    folders(parent)
        .into_iter()
        .filter(|path| path.join("manifest.json").is_file())
        .filter_map(|path| Some((parse_version(path.file_name()?.to_str()?)?, path)))
        .collect()
}

// Browsers name the folder "1.25.0_0"; the suffix is only an install counter.
fn parse_version(name: &str) -> Option<Vec<u32>> {
    name.split('_')
        .next()?
        .split('.')
        .map(|part| part.parse().ok())
        .collect()
}

// "_metadata" belongs to the store package and is refused in an unpacked extension.
fn copy(source: &Path, target: &Path) -> io::Result<()> {
    fs::create_dir_all(target)?;
    for entry in fs::read_dir(source)? {
        let entry = entry?;
        if entry.file_name() == "_metadata" {
            continue;
        }
        let destination = target.join(entry.file_name());
        if entry.file_type()?.is_dir() {
            copy(&entry.path(), &destination)?;
        } else {
            fs::copy(entry.path(), destination)?;
        }
    }
    Ok(())
}

/// The game must open even when the extension cannot be loaded.
pub fn install(webview: &ICoreWebView2) {
    let Some(folder) = folder() else { return };
    let (sender, receiver) = std::sync::mpsc::channel();
    let completed =
        ProfileAddBrowserExtensionCompletedHandler::create(Box::new(move |status, _| {
            let _ = sender.send(status);
            Ok(())
        }));
    let requested = (|| unsafe {
        webview
            .cast::<ICoreWebView2_13>()?
            .Profile()?
            .cast::<ICoreWebView2Profile7>()?
            .AddBrowserExtension(&HSTRING::from(folder.as_os_str()), &completed)
    })();
    if requested.is_ok() {
        let _ = wait_with_pump(receiver);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_compare_as_numbers() {
        assert_eq!(parse_version("1.25.0_0"), Some(vec![1, 25, 0]));
        assert!(parse_version("1.25.0_0") > parse_version("1.9.3_0"));
        assert_eq!(parse_version("123.tmp"), None);
        assert_eq!(parse_version("Temp"), None);
    }

    #[test]
    fn copy_leaves_out_store_metadata() {
        let root = env::temp_dir().join(format!("valor-extension-{}", std::process::id()));
        let source = root.join("1.2.0_0");
        fs::create_dir_all(source.join("_metadata")).unwrap();
        fs::create_dir_all(source.join("icons")).unwrap();
        fs::write(source.join("manifest.json"), "{}").unwrap();
        fs::write(source.join("icons/16.png"), "x").unwrap();
        copy(&source, &root.join("out")).unwrap();
        assert!(root.join("out/icons/16.png").is_file());
        assert!(!root.join("out/_metadata").exists());
        assert_eq!(versions(&root)[0].0, [1, 2, 0]);
        fs::remove_dir_all(root).unwrap();
    }
}
