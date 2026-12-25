use std::{
    cell::{Cell, RefCell},
    fs, io,
    path::PathBuf,
    rc::Rc,
};
use windows::core::{w, Result, HSTRING, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Controls::{EM_SETCUEBANNER, EM_SETLIMITTEXT, EM_SETMARGINS};
use windows::Win32::UI::WindowsAndMessaging::*;

use crate::{
    chests, extension,
    layout::{self, ACCOUNT_COUNT},
    showcase::{self, Art},
    status, theme,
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
const VISIBLE: u16 = 19;
const SELECT_ACCOUNT: u16 = 20;
const FPS: u16 = 24;
const ECONOMY: u16 = 25;
const FPS_30: u16 = 26;
const FPS_60: u16 = 27;
const FPS_MONITOR: u16 = 28;
const ECONOMY_ALL: u16 = 29;
const ECONOMY_HIDDEN: u16 = 30;
const ECONOMY_OFF: u16 = 31;
const SUMMARY: u16 = 32;
const OPTIMIZER: u16 = 33;
const SCREEN_IMAGE: u16 = 34;
const SCREEN_DEFAULT: u16 = 35;
const SCREEN_TOGGLE: u16 = 36;
/// The save changes about every 30 s, so it is read once every six chest ticks (15 s).
const STATUS_TICKS: u32 = 6;
const DEFAULT_FPS: u16 = 30;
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
    active: Vec<usize>,
    fps: u16,
    showcase: bool,
    accounts: [Preference; ACCOUNT_COUNT],
}

impl Preferences {
    fn load(file: PathBuf) -> Self {
        let mut value = Self {
            file,
            count: ACCOUNT_COUNT,
            columns: 0,
            active: (0..ACCOUNT_COUNT).collect(),
            fps: DEFAULT_FPS,
            showcase: true,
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
            for (account, line) in value
                .accounts
                .iter_mut()
                .zip(lines.by_ref().take(ACCOUNT_COUNT))
            {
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
            for line in lines {
                if let Some(selection) = line.strip_prefix("active=") {
                    value.active = parse_active(selection);
                } else if let Some(fps) = line.strip_prefix("fps=") {
                    value.fps = parse_fps(fps);
                } else if let Some(screen) = line.strip_prefix("tela=") {
                    value.showcase = screen != "0";
                }
            }
            value.active.truncate(value.count);
            value.count = value.active.len();
        }
        value
    }

    fn visible_indices(&self) -> &[usize] {
        &self.active
    }

    fn set_count(&mut self, count: usize) {
        let count = count.clamp(1, ACCOUNT_COUNT);
        self.active.truncate(count);
        for index in 0..ACCOUNT_COUNT {
            if self.active.len() == count {
                break;
            }
            if !self.active.contains(&index) {
                self.active.push(index);
            }
        }
        self.count = self.active.len();
    }

    fn toggle(&mut self, index: usize) {
        if let Some(position) = self.active.iter().position(|&id| id == index) {
            if self.active.len() > 1 {
                self.active.remove(position);
            }
        } else if index < ACCOUNT_COUNT {
            self.active.push(index);
        }
        self.count = self.active.len();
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
        let active = self
            .active
            .iter()
            .map(|index| (index + 1).to_string())
            .collect::<Vec<_>>()
            .join(",");
        let _ = writeln!(text, "active={active}");
        let _ = writeln!(text, "fps={}", self.fps);
        let _ = writeln!(text, "tela={}", u8::from(self.showcase));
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

// 0 follows the monitor; anything unknown falls back to the light default.
fn parse_fps(value: &str) -> u16 {
    value
        .trim()
        .parse()
        .ok()
        .filter(|fps| [0, 30, 60].contains(fps))
        .unwrap_or(DEFAULT_FPS)
}

// Invalid/empty explicit selections fail closed to the first original profile.
fn parse_active(selection: &str) -> Vec<usize> {
    let mut active = Vec::new();
    for id in selection
        .split(',')
        .filter_map(|id| id.trim().parse::<usize>().ok())
    {
        if (1..=ACCOUNT_COUNT).contains(&id) && !active.contains(&(id - 1)) {
            active.push(id - 1);
        }
    }
    if active.is_empty() {
        active.push(0);
    }
    active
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
        Ok(pane)
    }

    fn open_panel(
        &self,
        window: HWND,
        index: usize,
        zoom: u16,
        muted: bool,
        proxy: Option<&str>,
        fps: u16,
    ) -> AppResult<()> {
        let panel = Panel::open(window, index + 1, proxy, fps)?;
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
        let actions = [
            (self.reload, 84),
            (self.mute, 64),
            (self.focus, 55),
            (self.options, 66),
        ];
        let actions_width = actions.iter().map(|(_, width)| width + 3).sum::<i32>();
        // The status line gets a row of its own whenever the name and buttons fit side by side.
        let wide = width >= actions_width + 160;
        let (name_width, status_width, actions_top) = if wide {
            (width - 64 - actions_width - 3, width, top + 1)
        } else {
            (width - 64, width - actions_width - 3, top + 29)
        };
        place(self.number, left + 4, top + 5, 58, 20)?;
        place(self.name, left + 64, top + 5, name_width, 20)?;
        place(self.address, left - 3, top + 33, status_width, 20)?;
        let mut x = left + width - actions_width + 3;
        for (button, width) in actions {
            place(button, x, actions_top, width, 25)?;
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
    toolbar: [(HWND, i32); 13],
    chests: HWND,
    panels: Vec<PanelControls>,
    preferences: RefCell<Preferences>,
    focus: Cell<Option<usize>>,
    changing_route: Cell<bool>,
    ticks: Cell<u32>,
    arts: RefCell<[Rc<Art>; ACCOUNT_COUNT]>,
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
            (button(window, "Silenciar todos", MUTE_ALL)?, 124),
            (button(window, GAME_URL, GAME)?, 168),
            (button(window, "Exibir contas", VISIBLE)?, 115),
            (button(window, "FPS", FPS)?, 98),
            (button(window, "Economia", ECONOMY)?, 84),
            (button(window, "Resumo", SUMMARY)?, 74),
            (button(window, "Otimizador", OPTIMIZER)?, 92),
        ];
        let panels = preferences
            .accounts
            .iter()
            .enumerate()
            .map(|(index, account)| PanelControls::open(window, index, account))
            .collect::<AppResult<Vec<_>>>()?;
        for index in 0..ACCOUNT_COUNT {
            let account = &preferences.accounts[index];
            panels[index].open_panel(
                window,
                index,
                account.zoom,
                account.muted,
                None,
                preferences.fps,
            )?;
        }
        let hub = Self {
            window,
            toolbar,
            chests: button(window, "Baús: indisponível", CHEST_SUMMARY)?,
            panels,
            preferences: RefCell::new(preferences),
            focus: Cell::new(None),
            changing_route: Cell::new(false),
            ticks: Cell::new(0),
            arts: RefCell::new(load_arts(1)),
        };
        hub.update_toolbar()?;
        hub.update_chest_summary()?;
        Ok(hub)
    }

    pub fn arrange(&self) -> Result<()> {
        let mut area = RECT::default();
        unsafe { GetClientRect(self.window, &mut area)? };
        let mut x = 4;
        let mut y = 5;
        for (button, width) in self.toolbar {
            if x > 4 && x + width > area.right - 4 {
                x = 4;
                y += 33;
            }
            place(button, x, y, width, 28)?;
            x += width + 4;
        }
        let (summary_x, summary_y) = if area.right >= x + 250 {
            (area.right - 249, y)
        } else {
            (4, y + 33)
        };
        place(self.chests, summary_x, summary_y, 245, 28)?;
        let toolbar_height = summary_y + 38;
        let preferences = self.preferences.borrow();
        // Accounts keep their numeric order on screen, whatever the order they were shown in.
        let mut shown = preferences.visible_indices().to_vec();
        shown.sort_unstable();
        let bounds = layout::panel_bounds(
            self.window,
            &shown,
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
        self.preferences
            .borrow()
            .visible_indices()
            .iter()
            .map(|&index| {
                self.panels[index]
                    .panel
                    .borrow()
                    .as_ref()
                    .and_then(Panel::chest_counts)
            })
            .collect()
    }

    fn update_chest_summary(&self) -> Result<()> {
        set_text(
            self.chests,
            &chests::Summary::of(&self.chest_readings()).label(),
        )
    }

    pub fn refresh(&self) {
        let tick = self.ticks.get();
        self.ticks.set(tick.wrapping_add(1));
        for pane in &self.panels {
            if tick % STATUS_TICKS == 0 {
                let _ = pane.with_panel(Panel::read_status);
            }
            if let Some(status) = pane.panel.borrow().as_ref().and_then(Panel::status) {
                let line = status.line();
                if window_text(pane.address) != line {
                    let _ = set_text(pane.address, &line);
                }
            }
        }
        for &index in self.preferences.borrow().visible_indices() {
            let _ = self.panels[index].with_panel(Panel::read_chests);
        }
        let _ = self.update_chest_summary();
        self.update_showcase();
    }

    fn update_showcase(&self) {
        let enabled = self.preferences.borrow().showcase;
        for (pane, art) in self.panels.iter().zip(self.arts.borrow().iter()) {
            let _ = pane.with_panel(|panel| panel.show_economy(enabled.then_some(art)));
        }
    }

    fn reload_art(&self) -> AppResult<()> {
        let version = self.arts.borrow()[0].version + 1;
        self.arts.replace(load_arts(version));
        let mut preferences = self.preferences.borrow_mut();
        preferences.showcase = true;
        preferences.save()?;
        drop(preferences);
        self.update_showcase();
        Ok(())
    }

    fn pick_art(&self, account: Option<usize>) -> AppResult<()> {
        let Some(source) = showcase::pick(self.window) else {
            return Ok(());
        };
        if let Err(error) = showcase::choose(&source, account) {
            self.inform(&error.to_string(), w!("Imagem da economia"));
            return Ok(());
        }
        self.reload_art()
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
            let visible = self.preferences.borrow().visible_indices().contains(&index);
            if visible {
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
                let count = match id {
                    FEWER => (preferences.count - 1).max(1),
                    MORE => (preferences.count + 1).min(ACCOUNT_COUNT),
                    ONE => 1,
                    TWO => 2,
                    _ => 4,
                };
                preferences.set_count(count);
                preferences.save()?;
                drop(preferences);
                self.exit_focus()?;
                self.update_toolbar()?;
                self.update_chest_summary()?;
            }
            VISIBLE => {
                let labels: Vec<String> = (0..ACCOUNT_COUNT)
                    .map(|index| {
                        let preferences = self.preferences.borrow();
                        format!(
                            "[{}] Conta {} - {}",
                            if preferences.active.contains(&index) {
                                "x"
                            } else {
                                " "
                            },
                            index + 1,
                            preferences.accounts[index].name
                        )
                    })
                    .collect();
                let entries: Vec<_> = labels
                    .iter()
                    .enumerate()
                    .map(|(index, label)| (SELECT_ACCOUNT + index as u16, label.as_str()))
                    .collect();
                if let Some(choice) = select(self.window, self.toolbar[8].0, &entries)? {
                    self.command(choice, 0)?;
                }
            }
            SELECT_ACCOUNT..=23 => {
                let mut preferences = self.preferences.borrow_mut();
                preferences.toggle((id - SELECT_ACCOUNT) as usize);
                preferences.save()?;
                drop(preferences);
                self.exit_focus()?;
                self.update_toolbar()?;
                self.update_chest_summary()?;
            }
            FPS => {
                if let Some(choice) = select(
                    self.window,
                    self.toolbar[9].0,
                    &[
                        (FPS_30, "30 FPS, mais leve (recarrega as contas)"),
                        (FPS_60, "60 FPS (recarrega as contas)"),
                        (FPS_MONITOR, "Sem limite (recarrega as contas)"),
                    ],
                )? {
                    self.command(choice, 0)?;
                }
            }
            FPS_30 | FPS_60 | FPS_MONITOR => {
                let fps = match id {
                    FPS_30 => 30,
                    FPS_60 => 60,
                    _ => 0,
                };
                let mut preferences = self.preferences.borrow_mut();
                if preferences.fps == fps {
                    return Ok(());
                }
                preferences.fps = fps;
                preferences.save()?;
                drop(preferences);
                self.update_toolbar()?;
                // The rate belongs to the browser process, so each panel has to reopen.
                for index in 0..ACCOUNT_COUNT {
                    let proxy = self.panels[index].proxy.borrow().clone();
                    self.reopen(index, proxy)?;
                }
            }
            ECONOMY => {
                let screen = if self.preferences.borrow().showcase {
                    "Voltar à tela original do jogo"
                } else {
                    "Usar a tela personalizada"
                };
                if let Some(choice) = select(
                    self.window,
                    self.toolbar[10].0,
                    &[
                        (ECONOMY_ALL, "Ligar em todas as contas"),
                        (ECONOMY_HIDDEN, "Ligar só nas contas ocultas"),
                        (ECONOMY_OFF, "Desligar em todas"),
                        (SCREEN_IMAGE, "Escolher imagem ou GIF para todas..."),
                        (SCREEN_DEFAULT, "Usar o fantasminha padrão em todas"),
                        (SCREEN_TOGGLE, screen),
                    ],
                )? {
                    self.command(choice, 0)?;
                }
            }
            SCREEN_IMAGE => self.pick_art(None)?,
            SCREEN_DEFAULT => {
                showcase::reset(None)?;
                self.reload_art()?;
            }
            SCREEN_TOGGLE => {
                let mut preferences = self.preferences.borrow_mut();
                preferences.showcase = !preferences.showcase;
                preferences.save()?;
                drop(preferences);
                self.update_showcase();
            }
            ECONOMY_ALL | ECONOMY_HIDDEN | ECONOMY_OFF => {
                let visible = self.preferences.borrow().active.clone();
                for (index, pane) in self.panels.iter().enumerate() {
                    let on =
                        id == ECONOMY_ALL || (id == ECONOMY_HIDDEN && !visible.contains(&index));
                    pane.with_panel(|panel| panel.set_game_economy(on))?;
                }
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
                for index in 0..ACCOUNT_COUNT {
                    self.mute_account(index, muted)?;
                }
                self.preferences.borrow().save()?;
                self.update_toolbar()?;
            }
            GAME => self.panels[self
                .focus
                .get()
                .unwrap_or(self.preferences.borrow().active[0])]
            .with_panel(Panel::game)?,
            SUMMARY => {
                let accounts: Vec<_> = self
                    .panels
                    .iter()
                    .zip(&self.preferences.borrow().accounts)
                    .map(|(pane, account)| {
                        let status = pane.panel.borrow().as_ref().and_then(Panel::status);
                        (account.name.clone(), status)
                    })
                    .collect();
                self.inform(&status::summary(&accounts), w!("Resumo das contas"));
            }
            OPTIMIZER => {
                let first = self.preferences.borrow().active[0];
                self.open_optimizer(self.focus.get().unwrap_or(first))?;
            }
            CHEST_SUMMARY => {
                let readings = self.chest_readings();
                let details = chests::Summary::of(&readings)
                    .details_for(&readings, self.preferences.borrow().visible_indices());
                self.inform(&details, w!("Baús do Valor Idle"));
            }
            _ => {}
        }
        Ok(())
    }

    fn inform(&self, text: &str, title: PCWSTR) {
        unsafe {
            MessageBoxW(
                Some(self.window),
                &HSTRING::from(text),
                title,
                MB_ICONINFORMATION,
            );
        }
    }

    // The extension window needs room, so the account is focused first.
    fn open_optimizer(&self, index: usize) -> Result<()> {
        if extension::folder().is_none() {
            self.inform(extension::MISSING, w!("Otimizador"));
            return Ok(());
        }
        self.focus.set(Some(index));
        self.arrange()?;
        let pane = &self.panels[index];
        pane.with_panel(|panel| panel.toggle_optimizer(pane.address))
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
                        (10, "Abrir/fechar Otimizador"),
                        (11, "Imagem da economia desta conta..."),
                        (12, "Usar a imagem geral nesta conta"),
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
                    Some(10) => self.open_optimizer(index)?,
                    Some(11) => self.pick_art(Some(index))?,
                    Some(12) => {
                        showcase::reset(Some(index))?;
                        self.reload_art()?;
                    }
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
        self.reopen(index, proxy)
    }

    fn reopen(&self, index: usize, proxy: Option<String>) -> AppResult<()> {
        let pane = &self.panels[index];
        let previous = pane.proxy.borrow().clone();
        let (zoom, muted, fps) = {
            let preferences = self.preferences.borrow();
            let account = &preferences.accounts[index];
            (account.zoom, account.muted, preferences.fps)
        };
        set_text(pane.address, "Reabrindo painel…")?;
        self.changing_route.set(true);
        let old_panel = pane.panel.take();
        let result = (|| -> AppResult<()> {
            if let Some(panel) = old_panel {
                panel.close_for_route_change()?;
            }
            pane.open_panel(self.window, index, zoom, muted, proxy.as_deref(), fps)
        })();
        let result = match result {
            Ok(()) => {
                pane.proxy.replace(proxy);
                pane.editing_proxy.set(false);
                Ok(())
            }
            Err(error) => {
                let restore =
                    pane.open_panel(self.window, index, zoom, muted, previous.as_deref(), fps);
                let message = match restore {
                    Ok(()) => format!("Conta {}: falha ao reabrir o painel ({error}). Rota anterior restaurada.", index + 1),
                    Err(restore_error) => format!("Conta {}: falha ao reabrir o painel ({error}) e restaurar a anterior ({restore_error}). Tente aplicar a rota novamente no menu.", index + 1),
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
        set_text(
            self.window,
            &format!(
                "Valor Idle Hub - {} de 4 contas visíveis",
                preferences.count
            ),
        )?;
        let columns = if preferences.columns == 0 {
            "Auto".into()
        } else {
            preferences.columns.to_string()
        };
        set_text(self.toolbar[5].0, &format!("Colunas: {columns}"))?;
        let fps = match preferences.fps {
            0 => "FPS: livre".into(),
            fps => format!("FPS: {fps}"),
        };
        set_text(self.toolbar[9].0, &fps)?;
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

fn load_arts(version: u32) -> [Rc<Art>; ACCOUNT_COUNT] {
    std::array::from_fn(|account| Rc::new(Art::load(account, version)))
}

fn window_text(child: HWND) -> String {
    let mut buffer = [0u16; 512];
    let length = unsafe { GetWindowTextW(child, &mut buffer) } as usize;
    String::from_utf16_lossy(&buffer[..length])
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

#[cfg(test)]
mod selection_tests {
    use super::*;
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn fixture(content: &str) -> PathBuf {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let file = std::env::temp_dir().join(format!(
            "valor-selection-{}-{}.txt",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::write(&file, content).unwrap();
        file
    }

    const LEGACY: &str =
        "4\n4\n110\t0\tOriginal 1\n120\t1\tOriginal 2\n130\t0\tOriginal 3\n140\t1\tOriginal 4\n";

    #[test]
    fn legacy_retains_all_original_profiles() {
        let file = fixture(LEGACY);
        let preferences = Preferences::load(file.clone());
        assert_eq!(preferences.active, [0, 1, 2, 3]);
        assert_eq!(preferences.visible_indices(), [0, 1, 2, 3]);
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn selection_round_trip_preserves_four_account_preferences_and_count_limits() {
        let file = fixture(&format!("{LEGACY}active=1,4\n"));
        let mut preferences = Preferences::load(file.clone());
        assert_eq!(preferences.active, [0, 3]);
        assert_eq!(preferences.visible_indices(), [0, 3]);
        preferences.set_count(4);
        assert_eq!(preferences.visible_indices(), [0, 3, 1, 2]);
        preferences.set_count(1);
        assert_eq!(preferences.visible_indices(), [0]);
        preferences.toggle(3);
        preferences.save().unwrap();
        let reloaded = Preferences::load(file.clone());
        assert_eq!(reloaded.active, [0, 3]);
        assert_eq!(reloaded.count, 2);
        for (index, account) in reloaded.accounts.iter().enumerate() {
            assert_eq!(account.name, format!("Original {}", index + 1));
            assert_eq!(account.zoom, 110 + index as u16 * 10);
            assert_eq!(account.muted, index % 2 == 1);
        }
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn migration_and_all_nonempty_subsets() {
        for explicit in ["", "active=1,4,2,3\n", "active=1,4\n"] {
            let file = fixture(&format!("2{}{}", &LEGACY[1..], explicit));
            let mut preferences = Preferences::load(file.clone());
            assert_eq!(
                preferences.active,
                if explicit.is_empty() {
                    vec![0, 1]
                } else {
                    vec![0, 3]
                }
            );
            for mask in 1..16 {
                preferences.active = (0..4).filter(|index| mask & (1 << index) != 0).collect();
                preferences.count = preferences.active.len();
                preferences.save().unwrap();
                assert_eq!(Preferences::load(file.clone()).active, preferences.active);
                if preferences.count == 1 {
                    preferences.toggle(preferences.active[0]);
                    assert_eq!(preferences.count, 1);
                }
            }
            preferences.active = vec![0, 3];
            preferences.set_count(3);
            assert_eq!(preferences.active, [0, 3, 1]);
            fs::remove_file(file).unwrap();
        }
    }

    #[test]
    fn fps_defaults_to_light_and_round_trips() {
        let file = fixture(LEGACY);
        let mut preferences = Preferences::load(file.clone());
        assert_eq!(preferences.fps, 30);
        for fps in [0, 60, 30] {
            preferences.fps = fps;
            preferences.save().unwrap();
            let reloaded = Preferences::load(file.clone());
            assert_eq!(reloaded.fps, fps);
            assert_eq!(reloaded.active, preferences.active);
        }
        assert_eq!(parse_fps("999"), 30);
        assert_eq!(parse_fps("x"), 30);
        fs::remove_file(file).unwrap();
    }

    #[test]
    fn invalid_duplicate_and_empty_selections_are_bounded() {
        assert_eq!(parse_active("4,4,0,5,no,1"), [3, 0]);
        assert_eq!(parse_active(""), [0]);
        assert_eq!(parse_active("0,5,no"), [0]);
        let file = fixture(&format!("{LEGACY}active=\n"));
        assert_eq!(Preferences::load(file.clone()).visible_indices(), [0]);
        fs::remove_file(file).unwrap();
    }
}
