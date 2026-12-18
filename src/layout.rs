use windows::core::Result;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

pub const ACCOUNT_COUNT: usize = 4;
pub const TOOLBAR_HEIGHT: i32 = 68;

pub fn panel_bounds(
    window: HWND,
    count: usize,
    columns: usize,
    focus: Option<usize>,
) -> Result<[Option<RECT>; ACCOUNT_COUNT]> {
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client)? };
    let width = client.right;
    let height = (client.bottom - TOOLBAR_HEIGHT).max(0);
    let mut bounds = [None; ACCOUNT_COUNT];
    if width <= 8 || height <= 4 {
        return Ok(bounds);
    }
    if let Some(index) = focus {
        bounds[index] = Some(RECT {
            left: 4,
            top: TOOLBAR_HEIGHT,
            right: width - 4,
            bottom: client.bottom - 4,
        });
        return Ok(bounds);
    }
    let automatic = if width >= 800 { 2 } else { 1 };
    let available = (width / 330).max(1) as usize;
    let columns = if columns == 0 { automatic } else { columns };
    let columns = columns.min(available).min(count);
    let rows = count.div_ceil(columns);
    for (index, panel) in bounds.iter_mut().take(count).enumerate() {
        let col = index % columns;
        let row = index / columns;
        *panel = Some(RECT {
            left: width * col as i32 / columns as i32 + 4,
            top: TOOLBAR_HEIGHT + height * row as i32 / rows as i32,
            right: width * (col + 1) as i32 / columns as i32 - 4,
            bottom: TOOLBAR_HEIGHT + height * (row + 1) as i32 / rows as i32 - 4,
        });
    }
    Ok(bounds)
}
