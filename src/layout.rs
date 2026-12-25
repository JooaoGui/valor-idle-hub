use windows::core::Result;
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::UI::WindowsAndMessaging::GetClientRect;

pub const ACCOUNT_COUNT: usize = 4;

pub fn panel_bounds(
    window: HWND,
    active: &[usize],
    columns: usize,
    focus: Option<usize>,
    toolbar_height: i32,
) -> Result<[Option<RECT>; ACCOUNT_COUNT]> {
    let mut client = RECT::default();
    unsafe { GetClientRect(window, &mut client)? };
    Ok(bounds_for_client(
        client,
        active,
        columns,
        focus,
        toolbar_height,
    ))
}

fn bounds_for_client(
    client: RECT,
    active: &[usize],
    columns: usize,
    focus: Option<usize>,
    toolbar_height: i32,
) -> [Option<RECT>; ACCOUNT_COUNT] {
    let count = active.len();
    let width = client.right;
    let height = (client.bottom - toolbar_height).max(0);
    let mut bounds = [None; ACCOUNT_COUNT];
    if width <= 8 || height <= 4 || count == 0 {
        return bounds;
    }
    if let Some(index) = focus.filter(|index| active.contains(index)) {
        bounds[index] = Some(RECT {
            left: 4,
            top: toolbar_height,
            right: width - 4,
            bottom: client.bottom - 4,
        });
        return bounds;
    }
    let automatic = if width >= 800 { 2 } else { 1 };
    let available = (width / 330).max(1) as usize;
    let columns = if columns == 0 { automatic } else { columns };
    let columns = columns.min(available).min(count);
    let rows = count.div_ceil(columns);
    for (position, &index) in active.iter().enumerate() {
        let col = position % columns;
        let row = position / columns;
        bounds[index] = Some(RECT {
            left: width * col as i32 / columns as i32 + 4,
            top: toolbar_height + height * row as i32 / rows as i32,
            right: width * (col + 1) as i32 / columns as i32 - 4,
            bottom: toolbar_height + height * (row + 1) as i32 / rows as i32 - 4,
        });
    }
    bounds
}

#[cfg(test)]
mod selection_tests {
    use super::*;

    #[test]
    fn nonconsecutive_profiles_use_compact_positions_and_original_focus() {
        let client = RECT {
            left: 0,
            top: 0,
            right: 1200,
            bottom: 800,
        };
        let bounds = bounds_for_client(client, &[0, 3], 2, None, 43);
        assert!(bounds[1].is_none() && bounds[2].is_none());
        assert_eq!(bounds[0].unwrap().left, 4);
        assert_eq!(bounds[3].unwrap().left, 604);
        assert_eq!(bounds[0].unwrap().top, bounds[3].unwrap().top);
        let focused = bounds_for_client(client, &[0, 3], 2, Some(3), 43);
        assert!(focused[..3].iter().all(Option::is_none));
        assert_eq!(focused[3].unwrap().right, 1196);
        let inactive_focus = bounds_for_client(client, &[0, 3], 2, Some(1), 43);
        assert!(inactive_focus[1].is_none() && inactive_focus[3].is_some());
        let single = bounds_for_client(client, &[0], 4, None, 43);
        assert!(single[3].is_none());
        assert_eq!(single[0].unwrap().right, 1196);
    }
}
