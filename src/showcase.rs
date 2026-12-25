//! Picture shown in the game's economy mode: the bundled ghost or any file the user picks.
use std::{fs, io, path::Path, path::PathBuf};
use windows::core::{w, HSTRING, PWSTR};
use windows::Win32::Foundation::HWND;
use windows::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OFN_NOCHANGEDIR, OPENFILENAMEW,
};

use crate::{layout::ACCOUNT_COUNT, AppResult};

pub const SCRIPT: &str = include_str!("showcase.js");
const DEFAULT: &[u8] = include_bytes!("../assets/economia.gif");
const MAX_BYTES: u64 = 4 * 1024 * 1024;

pub struct Art {
    pub version: u32,
    pub uri: String,
}

/// `None` is the picture shared by every account without one of its own.
fn file(account: Option<usize>) -> AppResult<PathBuf> {
    let name = match account {
        Some(index) => format!("economia-{}.img", index + 1),
        None => "economia.img".into(),
    };
    Ok(crate::webview::data_root()?.join(name))
}

impl Art {
    /// A missing or damaged picture falls back to the bundled one.
    pub fn load(account: usize, version: u32) -> Self {
        let stored = |owner| file(owner).and_then(|path| read(&path));
        let uri = stored(Some(account)).or_else(|_| stored(None)).map_or_else(
            |_| data_uri("image/gif", DEFAULT),
            |(kind, bytes)| data_uri(kind, &bytes),
        );
        Self { version, uri }
    }
}

/// A picture for every account replaces the individual ones.
pub fn choose(source: &Path, account: Option<usize>) -> AppResult<()> {
    // Writing the bytes, unlike a copy, does not inherit a read-only attribute.
    let (_, bytes) = read(source)?;
    if account.is_none() {
        reset(None)?;
    }
    fs::write(file(account)?, bytes)?;
    Ok(())
}

/// Forgets one account's picture, or all of them with `None`.
pub fn reset(account: Option<usize>) -> AppResult<()> {
    let owners = match account {
        Some(_) => vec![account],
        None => (0..ACCOUNT_COUNT).map(Some).chain([None]).collect(),
    };
    for owner in owners {
        match fs::remove_file(file(owner)?) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            _ => {}
        }
    }
    Ok(())
}

pub fn pick(owner: HWND) -> Option<PathBuf> {
    let mut buffer = [0u16; 1024];
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: w!("Imagens e GIFs\0*.gif;*.png;*.webp;*.jpg;*.jpeg\0"),
        lpstrFile: PWSTR(buffer.as_mut_ptr()),
        nMaxFile: buffer.len() as u32,
        lpstrTitle: w!("Imagem do modo economia"),
        Flags: OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR,
        ..Default::default()
    };
    if !unsafe { GetOpenFileNameW(&mut dialog) }.as_bool() {
        return None;
    }
    let length = buffer.iter().position(|&unit| unit == 0)?;
    Some(PathBuf::from(
        HSTRING::from_wide(&buffer[..length]).to_os_string(),
    ))
}

fn read(path: &Path) -> AppResult<(&'static str, Vec<u8>)> {
    if fs::metadata(path)?.len() > MAX_BYTES {
        return Err(io::Error::other("A imagem precisa ter no máximo 4 MB.").into());
    }
    let bytes = fs::read(path)?;
    let kind =
        mime(&bytes).ok_or_else(|| io::Error::other("Use uma imagem GIF, PNG, WebP ou JPG."))?;
    Ok((kind, bytes))
}

fn mime(bytes: &[u8]) -> Option<&'static str> {
    match bytes {
        [b'G', b'I', b'F', b'8', ..] => Some("image/gif"),
        [0x89, b'P', b'N', b'G', ..] => Some("image/png"),
        [0xFF, 0xD8, 0xFF, ..] => Some("image/jpeg"),
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => Some("image/webp"),
        _ => None,
    }
}

fn data_uri(kind: &str, bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut text = format!("data:{kind};base64,");
    text.reserve(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let group = chunk
            .iter()
            .chain([0, 0].iter())
            .take(3)
            .fold(0u32, |group, &byte| group << 8 | u32::from(byte));
        for index in 0..4 {
            text.push(if index <= chunk.len() {
                ALPHABET[(group >> (18 - 6 * index) & 63) as usize] as char
            } else {
                '='
            });
        }
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_pads_like_the_standard() {
        assert_eq!(data_uri("x", b"f"), "data:x;base64,Zg==");
        assert_eq!(data_uri("x", b"fo"), "data:x;base64,Zm8=");
        assert_eq!(data_uri("x", b"foobar"), "data:x;base64,Zm9vYmFy");
    }

    #[test]
    fn only_real_images_are_accepted() {
        assert_eq!(mime(DEFAULT), Some("image/gif"));
        assert_eq!(mime(b"RIFF1234WEBPxx"), Some("image/webp"));
        assert_eq!(mime(b"<svg onload=x>"), None);
        assert_eq!(mime(b""), None);
    }
}
