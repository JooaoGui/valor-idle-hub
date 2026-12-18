use windows::core::{w, BOOL, PCWSTR};
use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};
use windows::Win32::Graphics::Gdi::*;
use windows::Win32::UI::Controls::{
    DRAWITEMSTRUCT, MEASUREITEMSTRUCT, ODS_DISABLED, ODS_FOCUS, ODS_SELECTED, ODT_BUTTON, ODT_MENU,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowTextW, SetMenuInfo, HMENU, MENUINFO, MIM_BACKGROUND, WM_CTLCOLORBTN, WM_CTLCOLOREDIT,
    WM_CTLCOLORSTATIC, WM_DRAWITEM, WM_MEASUREITEM,
};

const BLACK: COLORREF = COLORREF(0x000000);
const FIELD: COLORREF = COLORREF(0x151515);
const BORDER: COLORREF = COLORREF(0x303030);
const SELECTED: COLORREF = COLORREF(0x343434);
const FOCUS: COLORREF = COLORREF(0x919191);
const TEXT: COLORREF = COLORREF(0xececec);
const MUTED_TEXT: COLORREF = COLORREF(0x959595);

thread_local! {
    static RESOURCES: Resources = Resources::new();
}

struct Resources {
    font: HFONT,
    field: HBRUSH,
}

impl Resources {
    fn new() -> Self {
        unsafe {
            Self {
                font: CreateFontW(
                    -14,
                    0,
                    0,
                    0,
                    FW_NORMAL.0 as i32,
                    0,
                    0,
                    0,
                    DEFAULT_CHARSET,
                    OUT_DEFAULT_PRECIS,
                    CLIP_DEFAULT_PRECIS,
                    CLEARTYPE_QUALITY,
                    0,
                    w!("Segoe UI"),
                ),
                field: CreateSolidBrush(FIELD),
            }
        }
    }
}

impl Drop for Resources {
    fn drop(&mut self) {
        unsafe {
            let _ = DeleteObject(self.font.into());
            let _ = DeleteObject(self.field.into());
        }
    }
}

pub fn font() -> HGDIOBJ {
    RESOURCES.with(|resources| {
        if resources.font.is_invalid() {
            unsafe { GetStockObject(DEFAULT_GUI_FONT) }
        } else {
            resources.font.into()
        }
    })
}

pub fn background() -> HBRUSH {
    HBRUSH(unsafe { GetStockObject(BLACK_BRUSH) }.0)
}

pub fn caption(window: HWND) {
    unsafe {
        let _ = DwmSetWindowAttribute(
            window,
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&BOOL(1) as *const BOOL).cast(),
            std::mem::size_of::<BOOL>() as u32,
        );
    }
}

pub fn menu_background(menu: HMENU) {
    let info = MENUINFO {
        cbSize: std::mem::size_of::<MENUINFO>() as u32,
        fMask: MIM_BACKGROUND,
        hbrBack: background(),
        ..Default::default()
    };
    unsafe {
        let _ = SetMenuInfo(menu, &info);
    }
}

pub fn message(message: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    match message {
        WM_CTLCOLORBTN | WM_CTLCOLORSTATIC | WM_CTLCOLOREDIT => {
            let dc = HDC(wparam.0 as _);
            let field = message == WM_CTLCOLOREDIT;
            let brush = if field {
                RESOURCES.with(|resources| resources.field)
            } else {
                background()
            };
            unsafe {
                SetTextColor(dc, if field { TEXT } else { MUTED_TEXT });
                SetBkColor(dc, if field { FIELD } else { BLACK });
            }
            Some(LRESULT(brush.0 as isize))
        }
        WM_DRAWITEM => {
            let item = unsafe { (lparam.0 as *const DRAWITEMSTRUCT).as_ref()? };
            draw(item).then_some(LRESULT(1))
        }
        WM_MEASUREITEM => {
            let item = unsafe { (lparam.0 as *mut MEASUREITEMSTRUCT).as_mut()? };
            if item.CtlType != ODT_MENU {
                return None;
            }
            item.itemWidth = 245;
            item.itemHeight = 28;
            Some(LRESULT(1))
        }
        _ => None,
    }
}

fn draw(item: &DRAWITEMSTRUCT) -> bool {
    let menu = item.CtlType == ODT_MENU;
    if !menu && item.CtlType != ODT_BUTTON {
        return false;
    }
    let mut buffer = [0u16; 256];
    let text = if menu {
        let label = PCWSTR(item.itemData as *const u16);
        if label.is_null() {
            return false;
        }
        unsafe { label.as_wide() }.to_vec()
    } else {
        let length = unsafe { GetWindowTextW(item.hwndItem, &mut buffer) } as usize;
        buffer[..length].to_vec()
    };
    let selected = item.itemState.0 & ODS_SELECTED.0 != 0;
    let focused = item.itemState.0 & ODS_FOCUS.0 != 0;
    let fill = if selected {
        SELECTED
    } else if menu {
        BLACK
    } else {
        FIELD
    };
    let dc = item.hDC;
    let mut label_rect = item.rcItem;
    let padding = if menu { 9 } else { 5 };
    label_rect.left += padding;
    label_rect.right -= padding;
    let mut text = text;
    unsafe {
        let saved = SaveDC(dc);
        let brush = HBRUSH(GetStockObject(DC_BRUSH).0);
        SetDCBrushColor(dc, fill);
        FillRect(dc, &item.rcItem, brush);
        if !menu {
            SetDCBrushColor(dc, if focused { FOCUS } else { BORDER });
            FrameRect(dc, &item.rcItem, brush);
        }
        SetTextColor(
            dc,
            if item.itemState.0 & ODS_DISABLED.0 != 0 {
                MUTED_TEXT
            } else {
                TEXT
            },
        );
        SetBkMode(dc, TRANSPARENT);
        SelectObject(dc, font());
        let align = if menu { DT_LEFT } else { DT_CENTER };
        if !text.is_empty() && label_rect.left < label_rect.right {
            DrawTextW(
                dc,
                &mut text,
                &mut label_rect,
                align | DT_VCENTER | DT_SINGLELINE | DT_END_ELLIPSIS | DT_NOPREFIX,
            );
        }
        let _ = RestoreDC(dc, saved);
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    use windows::Win32::Foundation::RECT;

    #[test]
    fn paints_dark_buttons_and_popup_items() {
        unsafe {
            let dc = CreateCompatibleDC(None);
            let bitmap = CreateBitmap(96, 28, 1, 32, None);
            let previous = SelectObject(dc, bitmap.into());
            let mut item = DRAWITEMSTRUCT {
                CtlType: ODT_BUTTON,
                hDC: dc,
                rcItem: RECT {
                    left: 0,
                    top: 0,
                    right: 96,
                    bottom: 28,
                },
                ..Default::default()
            };
            let button_drawn = draw(&item);
            let button_fill = GetPixel(dc, 2, 2);
            item.CtlType = ODT_MENU;
            item.itemData = w!("Opções").as_ptr() as usize;
            let menu_drawn = draw(&item);
            let menu_fill = GetPixel(dc, 2, 2);
            item.itemState = ODS_SELECTED;
            let selected_drawn = draw(&item);
            let selected_fill = GetPixel(dc, 2, 2);
            SelectObject(dc, previous);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            assert!(button_drawn && menu_drawn && selected_drawn);
            assert_eq!(button_fill, FIELD);
            assert_eq!(menu_fill, BLACK);
            assert_eq!(selected_fill, SELECTED);
        }
    }
}
