use std::{
    cell::{Cell, RefCell},
    fs, io,
    path::PathBuf,
};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Controls::{EM_SETCUEBANNER, EM_SETLIMITTEXT, EM_SETMARGINS};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::{
    chests,
    layout::{self, ACCOUNT_COUNT},
    theme,
    webview::{Panel, GAME_URL},
    AppResult,
};

pub const EXIT_FOCUS: u32 = WM_APP + 1;
pub const CHEST_TIMER: usize = 1;
const FEWER: u16 = 10;
const MORE: u16 = 11;
const ONE: u16 = 12;
const TWO: u16 = 13;
const FOUR: u16 = 14;
const COLUMNS: u16 = 15;
const MUTE_ALL: u16 = 16;
const GAME: u16 = 17;
const CHEST_SUMMARY: u16 = 18;
const ACCOUNT_START: u16 = 100;
const ACCOUNT_STEP: u16 = 10;
const NAME: u16 = 0;
const RELOAD: u16 = 1;
const MUTE: u16 = 2;
const FOCUS: u16 = 3;
const OPTIONS: u16 = 4;
const APPLY_PROXY: u16 = 5;

struct Preference {
    name: String,
    zoom: u16,
    muted: bool,
}

struct Preferences {
    file: PathBuf,
    count: usize,
    columns: usize,
    accounts: [Preference; ACCOUNT_COUNT],
}

impl Preferences {
    fn load(file: PathBuf) -> Self {
        let mut value = Self {
            file,
            count: ACCOUNT_COUNT,
            columns: 0,
            accounts: std::array::from_fn(|index| Preference {
                name: if index == 0 {
                    "Principal".into()
                } else {
                    format!("Conta {}", index + 1)
                },
                zoom: 100,
                muted: false,
            }),
        };
        if let Ok(content) = fs::read_to_string(&value.file) {
            let mut lines = content.lines();
            value.count = lines
                .next()
                .and_then(|line| line.parse().ok())
                .unwrap_or(ACCOUNT_COUNT)
                .clamp(1, ACCOUNT_COUNT);
            value.columns = lines
                .next()
                .and_then(|line| line.parse().ok())
                .unwrap_or(0)
                .min(ACCOUNT_COUNT);
            for (account, line) in value.accounts.iter_mut().zip(lines) {
                let mut fields = line.splitn(3, '\t');
                account.zoom = fields
                    .next()
                    .and_then(|field| field.parse().ok())
                    .unwrap_or(100)
                    .clamp(50, 200);
                account.muted = fields.next() == Some("1");
                if let Some(name) = fields.next() {
                    account.name = name.chars().take(48).collect();
                }
            }
        }
        value
    }

    fn save(&self) -> std::io::Result<()> {
        use std::fmt::Write;
        let mut text = format!("{}\n{}\n", self.count, self.columns);
        for account in &self.accounts {
            let _ = writeln!(
                text,
                "{}\t{}\t{}",
                account.zoom,
                u8::from(account.muted),
                account.name
            );
        }
        let pending = self
            .file
            .with_extension(format!("{}.tmp", std::process::id()));
        fs::write(&pending, text)?;
        let result = fs::rename(&pending, &self.file);
        if result.is_err() {
            let _ = fs::remove_file(pending);
        }
        result
    }
}

struct PanelControls {
    panel: RefCell<Option<Panel>>,
    proxy: RefCell<Option<String>>,
    editing_proxy: Cell<bool>,
    number: HWND,
    name: HWND,
    address: HWND,
    reload: HWND,
    mute: HWND,
    focus: HWND,
    options: HWND,
    proxy_input: HWND,
    apply_proxy: HWND,
}

impl PanelControls {
    fn open(window: HWND, index: usize, preference: &Preference) -> AppResult<Self> {
        let base = ACCOUNT_START + index as u16 * ACCOUNT_STEP;
        let number = control(
            window,
            w!("STATIC"),
            &format!("Conta {}", index + 1),
            0,
            WINDOW_STYLE(0),
        )?;
        let name = control(
            window,
            w!("EDIT"),
            &preference.name,
            base + NAME,
            WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        )?;
        unsafe {
            SendMessageW(name, EM_SETLIMITTEXT, Some(WPARAM(48)), None);
        }
        let address = control(
            window,
            w!("EDIT"),
            "Carregando…",
            0,
            WINDOW_STYLE((ES_READONLY | ES_AUTOHSCROLL) as u32),
        )?;
        let reload = button(window, "Recarregar", base + RELOAD)?;
        let mute = button(window, mute_label(preference.muted), base + MUTE)?;
        let focus = button(window, "Foco", base + FOCUS)?;
        let options = button(window, &zoom_label(preference.zoom), base + OPTIONS)?;
        let proxy_input = control(
            window,
            w!("EDIT"),
            "",
            0,
            WS_TABSTOP | WINDOW_STYLE(ES_AUTOHSCROLL as u32),
        )?;
        unsafe {
            SendMessageW(proxy_input, EM_SETLIMITTEXT, Some(WPARAM(254)), None);
            SendMessageW(
                proxy_input,
                EM_SETCUEBANNER,
                Some(WPARAM(1)),
                Some(LPARAM(w!("Proxy: servidor:porta").as_ptr() as isize)),
            );
        }
        let apply_proxy = button(window, "Aplicar proxy", base + APPLY_PROXY)?;
        let pane = Self {
            panel: RefCell::new(None),
            proxy: RefCell::new(None),
            editing_proxy: Cell::new(false),
            number,
            name,
            address,
            reload,
            mute,
            focus,
            options,
            proxy_input,
            apply_proxy,
        };
        pane.open_panel(window, index, preference.zoom, preference.muted, None)?;
        Ok(pane)
    }

    fn open_panel(
        &self,
        window: HWND,
        index: usize,
        zoom: u16,
        muted: bool,
        proxy: Option<&str>,
    ) -> AppResult<()> {
        let panel = Panel::open(window, index + 1, proxy)?;
        panel.observe(window, self.address)?;
        panel.set_zoom(zoom)?;
        panel.set_muted(muted)?;
        panel.game()?;
        self.panel.replace(Some(panel));
        Ok(())
    }

    fn with_panel(&self, action: impl FnOnce(&Panel) -> Result<()>) -> Result<()> {
        self.panel.borrow().as_ref().map_or(Ok(()), action)
    }

    fn arrange(&self, bounds: Option<RECT>) -> Result<()> {
        let Some(mut rectangle) = bounds else {
            for child in [
                self.number,
                self.name,
                self.address,
                self.reload,
                self.mute,
                self.focus,
                self.options,
                self.proxy_input,
                self.apply_proxy,
            ] {
                unsafe {
                    let _ = ShowWindow(child, SW_HIDE);
                }
            }
            return self.with_panel(|panel| panel.show(None));
        };
        let left = rectangle.left;
        let top = rectangle.top;
        let width = rectangle.right - left;
        place(self.number, left + 4, top + 5, 58, 20)?;
        place(self.name, left + 64, top + 2, width - 64, 24)?;
        let actions = [
            (self.reload, 74),
            (self.mute, 60),
            (self.focus, 55),
            (self.options, 66),
        ];
        let actions_width = actions.iter().map(|(_, width)| width + 3).sum::<i32>();
        let address_width = (width - actions_width - 3).max(0);
        place(self.address, left, top + 30, address_width, 24)?;
        let mut x = left + address_width + 3;
        for (button, width) in actions {
            place(button, x, top + 29, width, 25)?;
            x += width + 3;
        }
        let header_height = if self.editing_proxy.get() {
            place(self.proxy_input, left, top + 57, width - 102, 24)?;
            place(self.apply_proxy, left + width - 98, top + 57, 98, 24)?;
            85
        } else {
            unsafe {
                let _ = ShowWindow(self.proxy_input, SW_HIDE);
                let _ = ShowWindow(self.apply_proxy, SW_HIDE);
            }
            57
        };
        rectangle.top = (top + header_height).min(rectangle.bottom);
        self.with_panel(|panel| panel.show(Some(rectangle)))
    }
}

pub struct Hub {
    window: HWND,
    toolbar: [(HWND, i32); 8],
    chests: HWND,
    panels: Vec<PanelControls>,
    preferences: RefCell<Preferences>,
    focus: Cell<Option<usize>>,
    changing_route: Cell<bool>,
}

impl Hub {
    pub fn open(window: HWND) -> AppResult<Self> {
        let preferences = Preferences::load(crate::webview::data_root()?.join("preferencias.txt"));
        let toolbar = [
            (button(window, "−", FEWER)?, 30),
            (button(window, "1 painel", ONE)?, 58),
            (button(window, "2 painéis", TWO)?, 64),
            (button(window, "4 painéis", FOUR)?, 64),
            (button(window, "+", MORE)?, 30),
            (button(window, "Colunas", COLUMNS)?, 98),
            (button(window, "Silenciar todos", MUTE_ALL)?, 108),
            (button(window, GAME_URL, GAME)?, 168),
        ];
        let panels = preferences
            .accounts
            .iter()
            .enumerate()
            .map(|(index, account)| PanelControls::open(window, index, account))
            .collect::<AppResult<Vec<_>>>()?;
        let hub = Self {
            window,
            toolbar,
            chests: button(window, "Baús: indisponível", CHEST_SUMMARY)?,
            panels,
            preferences: RefCell::new(preferences),
            focus: Cell::new(None),
            changing_route: Cell::new(false),
        };
        hub.update_toolbar()?;
        hub.update_chest_summary()?;
        Ok(hub)
    }

    pub fn arrange(&self) -> Result<()> {
        let mut x = 4;
        for (button, width) in self.toolbar {
            place(button, x, 5, width, 28)?;
            x += width + 4;
        }
        let mut area = RECT::default();
        unsafe { GetClientRect(self.window, &mut area)? };
        let inline_summary = area.right >= x + 250;
        let (summary_x, summary_y, toolbar_height) = if inline_summary {
            (area.right - 249, 5, 43)
        } else {
            (4, 38, 68)
        };
        place(self.chests, summary_x, summary_y, 245, 28)?;
        let preferences = self.preferences.borrow();
        let bounds = layout::panel_bounds(
            self.window,
            preferences.count,
            preferences.columns,
            self.focus.get(),
            toolbar_height,
        )?;
        drop(preferences);
        for (panel, bounds) in self.panels.iter().zip(bounds) {
            panel.arrange(bounds)?;
        }
        Ok(())
    }

    pub fn is_focused(&self) -> bool {
        self.focus.get().is_some()
    }

    pub fn changing_route(&self) -> bool {
        self.changing_route.get()
    }

    fn chest_readings(&self) -> Vec<Option<chests::Counts>> {
        self.panels
            .iter()
            .take(self.preferences.borrow().count)
            .map(|pane| pane.panel.borrow().as_ref().and_then(Panel::chest_counts))
            .collect()
    }

    fn update_chest_summary(&self) -> Result<()> {
        set_text(
            self.chests,
            &chests::Summary::of(&self.chest_readings()).label(),
        )
    }

    pub fn refresh_chests(&self) {
        let count = self.preferences.borrow().count;
        for pane in self.panels.iter().take(count) {
            let _ = pane.with_panel(Panel::read_chests);
        }
        let _ = self.update_chest_summary();
    }

    pub fn exit_focus(&self) -> Result<()> {
        self.focus.set(None);
        self.arrange()
    }

    pub fn command(&self, id: u16, notification: u16) -> AppResult<()> {
        if self.changing_route() {
            return Ok(());
        }
        if id >= ACCOUNT_START {
            let local = id - ACCOUNT_START;
            let index = (local / ACCOUNT_STEP) as usize;
            if index < self.panels.len() {
                return self.panel_command(index, local % ACCOUNT_STEP, notification);
            }
            return Ok(());
        }
        if notification != 0 {
            return Ok(());
        }
        match id {
            FEWER | MORE | ONE | TWO | FOUR => {
                let mut preferences = self.preferences.borrow_mut();
                preferences.count = match id {
                    FEWER => (preferences.count - 1).max(1),
                    MORE => (preferences.count + 1).min(ACCOUNT_COUNT),
                    ONE => 1,
                    TWO => 2,
                    _ => 4,
                };
                preferences.save()?;
                drop(preferences);
                self.exit_focus()?;
                self.update_chest_summary()?;
            }
            COLUMNS => {
                let anchor = self.toolbar[5].0;
                if let Some(columns) = select(
                    self.window,
                    anchor,
                    &[
                        (1, "Auto"),
                        (2, "1 coluna"),
                        (3, "2 colunas"),
                        (4, "3 colunas"),
                        (5, "4 colunas"),
                    ],
                )? {
                    let mut preferences = self.preferences.borrow_mut();
                    preferences.columns = (columns - 1) as usize;
                    preferences.save()?;
                    drop(preferences);
                    self.update_toolbar()?;
                    self.exit_focus()?;
                }
            }
            MUTE_ALL => {
                let muted = !self
                    .preferences
                    .borrow()
                    .accounts
                    .iter()
                    .all(|account| account.muted);
                for index in 0..self.panels.len() {
                    self.mute_account(index, muted)?;
                }
                self.preferences.borrow().save()?;
                self.update_toolbar()?;
            }
            GAME => self.panels[self.focus.get().unwrap_or(0)].with_panel(Panel::game)?,
            CHEST_SUMMARY => {
                let readings = self.chest_readings();
                let details = HSTRING::from(chests::Summary::of(&readings).details(&readings));
                unsafe {
                    MessageBoxW(
                        Some(self.window),
                        &details,
                        w!("Baús do Valor Idle"),
                        MB_ICONINFORMATION,
                    );
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn panel_command(&self, index: usize, action: u16, notification: u16) -> AppResult<()> {
        let pane = &self.panels[index];
        if action == NAME && notification == EN_CHANGE as u16 {
            let mut buffer = [0u16; 96];
            let length = unsafe { GetWindowTextW(pane.name, &mut buffer) } as usize;
            let name = String::from_utf16_lossy(&buffer[..length]).replace(['\t', '\r', '\n'], " ");
            let mut preferences = self.preferences.borrow_mut();
            if preferences.accounts[index].name != name {
                preferences.accounts[index].name = name;
                preferences.save()?;
            }
            return Ok(());
        }
        if notification != 0 {
            return Ok(());
        }
        match action {
            RELOAD => pane.with_panel(Panel::reload)?,
            APPLY_PROXY => {
                let mut buffer = [0u16; 255];
                let length = unsafe { GetWindowTextW(pane.proxy_input, &mut buffer) } as usize;
                let input = String::from_utf16_lossy(&buffer[..length]);
                self.change_route(index, Some(parse_proxy(&input)?))?;
            }
            MUTE => {
                let muted = !self.preferences.borrow().accounts[index].muted;
                self.mute_account(index, muted)?;
                self.preferences.borrow().save()?;
                self.update_toolbar()?;
            }
            FOCUS => {
                let entering = self.focus.get() != Some(index);
                self.focus.set(entering.then_some(index));
                self.arrange()?;
            }
            OPTIONS => {
                let route = match pane.proxy.borrow().as_deref() {
                    Some(proxy) => format!("Proxy/IP ativo: {proxy}…"),
                    None => "Proxy/IP (conexão direta)…".into(),
                };
                let selected = select(
                    self.window,
                    pane.options,
                    &[
                        (1, "Voltar"),
                        (2, "Avançar"),
                        (3, "Diminuir zoom"),
                        (4, "Aumentar zoom"),
                        (5, "Restaurar zoom"),
                        (6, "Limpar sessão…"),
                        (7, "Voltar ao Valor Idle"),
                        (8, &route),
                        (9, "IP local (conexão direta)"),
                    ],
                )?;
                match selected {
                    Some(1 | 2) => pane.with_panel(|panel| panel.history(selected == Some(2)))?,
                    Some(3..=5) => {
                        let mut preferences = self.preferences.borrow_mut();
                        let account = &mut preferences.accounts[index];
                        let zoom = match selected {
                            Some(3) => (account.zoom - 10).max(50),
                            Some(4) => (account.zoom + 10).min(200),
                            _ => 100,
                        };
                        pane.with_panel(|panel| panel.set_zoom(zoom))?;
                        account.zoom = zoom;
                        set_text(pane.options, &zoom_label(zoom))?;
                        preferences.save()?;
                    }
                    Some(6) => {
                        let question = HSTRING::from(format!(
                            "Apagar a sessão e os dados da Conta {} deste computador?",
                            index + 1
                        ));
                        if unsafe {
                            MessageBoxW(
                                Some(self.window),
                                &question,
                                w!("Limpar sessão"),
                                MB_YESNO | MB_DEFBUTTON2 | MB_ICONQUESTION,
                            )
                        } == IDYES
                        {
                            pane.with_panel(|panel| panel.clear_session(pane.address))?;
                        }
                    }
                    Some(7) => pane.with_panel(Panel::game)?,
                    Some(8) => {
                        let editing = !pane.editing_proxy.get();
                        pane.editing_proxy.set(editing);
                        self.arrange()?;
                    }
                    Some(9) => self.change_route(index, None)?,
                    _ => {}
                }
            }
            _ => {}
        }
        Ok(())
    }

    fn change_route(&self, index: usize, proxy: Option<String>) -> AppResult<()> {
        let pane = &self.panels[index];
        let previous = pane.proxy.borrow().clone();
        if pane.panel.borrow().is_some() && previous == proxy {
            pane.editing_proxy.set(false);
            return Ok(self.arrange()?);
        }
        let (zoom, muted) = {
            let preferences = self.preferences.borrow();
            let account = &preferences.accounts[index];
            (account.zoom, account.muted)
        };
        set_text(pane.address, "Alterando rota…")?;
        self.changing_route.set(true);
        let old_panel = pane.panel.take();
        let result = (|| -> AppResult<()> {
            if let Some(panel) = old_panel {
                panel.close_for_route_change()?;
            }
            pane.open_panel(self.window, index, zoom, muted, proxy.as_deref())
        })();
        let result = match result {
            Ok(()) => {
                pane.proxy.replace(proxy);
                pane.editing_proxy.set(false);
                Ok(())
            }
            Err(error) => {
                let restore = pane.open_panel(self.window, index, zoom, muted, previous.as_deref());
                let message = match restore {
                    Ok(()) => format!("Conta {}: falha ao trocar a rota ({error}). Rota anterior restaurada.", index + 1),
                    Err(restore_error) => format!("Conta {}: falha ao trocar a rota ({error}) e restaurar a anterior ({restore_error}). Tente aplicar a rota novamente no menu.", index + 1),
                };
                Err(io::Error::other(message).into())
            }
        };
        self.changing_route.set(false);
        if pane.panel.borrow().is_none() {
            set_text(pane.address, "Falha ao abrir painel")?;
        }
        self.arrange()?;
        self.update_chest_summary()?;
        result
    }

    fn mute_account(&self, index: usize, muted: bool) -> Result<()> {
        self.panels[index].with_panel(|panel| panel.set_muted(muted))?;
        self.preferences.borrow_mut().accounts[index].muted = muted;
        set_text(self.panels[index].mute, mute_label(muted))
    }

    fn update_toolbar(&self) -> Result<()> {
        let preferences = self.preferences.borrow();
        let columns = if preferences.columns == 0 {
            "Auto".into()
        } else {
            preferences.columns.to_string()
        };
        set_text(self.toolbar[5].0, &format!("Colunas: {columns}"))?;
        set_text(
            self.toolbar[6].0,
            if preferences.accounts.iter().all(|account| account.muted) {
                "Ativar todo som"
            } else {
                "Silenciar todos"
            },
        )
    }
}

fn parse_proxy(input: &str) -> io::Result<String> {
    let invalid = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Informe servidor:porta ou http://, https:// ou socks5:// seguido de servidor:porta, sem credenciais.",
        )
    };
    let (scheme, address) = input
        .trim()
        .split_once("://")
        .unwrap_or(("http", input.trim()));
    let (host, port) = address.rsplit_once(':').ok_or_else(invalid)?;
    let port = port
        .parse::<u16>()
        .ok()
        .filter(|port| *port != 0)
        .ok_or_else(invalid)?;
    let valid_host = if let Some(ipv6) = host
        .strip_prefix('[')
        .and_then(|host| host.strip_suffix(']'))
    {
        ipv6.parse::<std::net::Ipv6Addr>().is_ok()
    } else {
        host.trim_end_matches('.').split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && !label.starts_with('-')
                && !label.ends_with('-')
                && label
                    .bytes()
                    .all(|byte| byte.is_ascii_alphanumeric() || byte == b'-')
        })
    };
    if !valid_host || !matches!(scheme, "http" | "https" | "socks5") {
        return Err(invalid());
    }
    Ok(format!("{scheme}://{host}:{port}"))
}

fn mute_label(muted: bool) -> &'static str {
    if muted {
        "Ativar"
    } else {
        "Mutar"
    }
}

fn zoom_label(zoom: u16) -> String {
    format!("{zoom}% ▾")
}

fn button(parent: HWND, label: &str, id: u16) -> Result<HWND> {
    control(
        parent,
        w!("BUTTON"),
        label,
        id,
        WS_TABSTOP | WINDOW_STYLE(BS_OWNERDRAW as u32),
    )
}

fn control(parent: HWND, class: PCWSTR, label: &str, id: u16, style: WINDOW_STYLE) -> Result<HWND> {
    unsafe {
        let child = CreateWindowExW(
            Default::default(),
            class,
            &HSTRING::from(label),
            WS_CHILD | style,
            0,
            0,
            0,
            0,
            Some(parent),
            Some(HMENU(usize::from(id) as _)),
            None,
            None,
        )?;
        let font = theme::font();
        SendMessageW(
            child,
            WM_SETFONT,
            Some(WPARAM(font.0 as usize)),
            Some(LPARAM(1)),
        );
        if class.as_wide() == w!("EDIT").as_wide() {
            SendMessageW(
                child,
                EM_SETMARGINS,
                Some(WPARAM((EC_LEFTMARGIN | EC_RIGHTMARGIN) as usize)),
                Some(LPARAM(7 | (7 << 16))),
            );
        }
        Ok(child)
    }
}

fn place(child: HWND, x: i32, y: i32, width: i32, height: i32) -> Result<()> {
    unsafe {
        SetWindowPos(
            child,
            None,
            x,
            y,
            width.max(0),
            height,
            SWP_NOACTIVATE | SWP_NOZORDER | SWP_SHOWWINDOW,
        )
    }
}

fn set_text(child: HWND, label: &str) -> Result<()> {
    unsafe { SetWindowTextW(child, &HSTRING::from(label)) }
}

fn select(window: HWND, anchor: HWND, entries: &[(u16, &str)]) -> Result<Option<u16>> {
    unsafe {
        let menu = CreatePopupMenu()?;
        theme::menu_background(menu);
        let labels: Vec<_> = entries
            .iter()
            .map(|(_, label)| HSTRING::from(*label))
            .collect();
        let chosen = (|| {
            for (index, ((id, _), label)) in entries.iter().zip(&labels).enumerate() {
                let item = MENUITEMINFOW {
                    cbSize: std::mem::size_of::<MENUITEMINFOW>() as u32,
                    fMask: MIIM_FTYPE | MIIM_ID | MIIM_DATA | MIIM_STRING,
                    fType: MFT_OWNERDRAW,
                    wID: u32::from(*id),
                    dwItemData: label.as_ptr() as usize,
                    dwTypeData: windows::core::PWSTR(label.as_ptr().cast_mut()),
                    ..Default::default()
                };
                InsertMenuItemW(menu, index as u32, true, &item)?;
            }
            let mut bounds = RECT::default();
            GetWindowRect(anchor, &mut bounds)?;
            let id = TrackPopupMenu(
                menu,
                TPM_LEFTALIGN | TPM_RETURNCMD,
                bounds.left,
                bounds.bottom,
                None,
                window,
                None,
            )
            .0 as u16;
            Ok((id != 0).then_some(id))
        })();
        let _ = DestroyMenu(menu);
        chosen
    }
}
