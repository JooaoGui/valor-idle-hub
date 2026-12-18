use windows::core::Result;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

use crate::webview::Panel;

pub const ACCOUNT_COUNT: usize = 4;

pub fn arrange(window: HWND, panels: &[Panel]) -> Result<()> {
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client)? };
    let middle_x = client.right / 2;
    let middle_y = client.bottom / 2;
    let columns = [0, middle_x, client.right];
    let rows = [0, middle_y, client.bottom];
    for (index, panel) in panels.iter().enumerate() {
        let col = index % 2;
        let row = index / 2;
        panel.set_bounds(RECT {
            left: columns[col],
            top: rows[row],
            right: columns[col + 1],
            bottom: rows[row + 1],
        })?;
    }
    Ok(())
}
