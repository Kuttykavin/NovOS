//! NovOS Navigator (File Explorer)
//!
//! M10 Platform Validation Application.
//! Uses NovUI, VFS, Clipboard, MIME, and Overlay Layer.

use alloc::format;
use alloc::string::String;
use alloc::vec::Vec;
use crate::novui::app::{App, AppEvent, AppId, EventResult, Version, WidgetId};
use crate::novui::view::View;
use crate::novui::state::{AppState, SelectionModel};
use crate::platform::mime;
use crate::platform::clipboard;
use crate::fs;
use crate::ndl::color;

// ── Widget IDs ────────────────────────────────────────────────────────────────

mod ids {
    pub const SIDEBAR_HOME:  u32 = 10;
    pub const SIDEBAR_DOCS:  u32 = 11;
    pub const SIDEBAR_PICS:  u32 = 12;

    pub const TOOLBAR_UP:    u32 = 20;
    pub const TOOLBAR_NEW:   u32 = 21;
    pub const TOOLBAR_VIEW:  u32 = 22;

    pub const VIEW_TOGGLE:   u32 = 30;

    // Dynamic IDs starting from 100
}

#[derive(Clone, Copy, PartialEq)]
enum ViewMode {
    List,
    Grid,
}

pub struct ExplorerApp {
    state: AppState,
    current_path: String,
    view_mode: ViewMode,
    selection: SelectionModel,
    files: Vec<fs::FileInfo>,
    context_menu_open: bool,
}

impl ExplorerApp {
    pub fn new() -> Self {
        let mut app = ExplorerApp {
            state: AppState::new(),
            current_path: String::from("/"),
            view_mode: ViewMode::List,
            selection: SelectionModel::new(true),
            files: Vec::new(),
            context_menu_open: false,
        };
        app.refresh();
        app
    }

    fn refresh(&mut self) {
        if let Ok(entries) = fs::read_dir(&self.current_path) {
            self.files = entries;
            self.files.sort_by(|a, b| {
                if a.is_dir && !b.is_dir { core::cmp::Ordering::Less }
                else if !a.is_dir && b.is_dir { core::cmp::Ordering::Greater }
                else { a.name.cmp(&b.name) }
            });
        }
        self.selection.clear();
        self.state.dirty = true;
    }

    fn navigate(&mut self, path: &str) {
        self.current_path = String::from(path);
        self.refresh();
    }
}

impl App for ExplorerApp {
    fn id(&self) -> AppId { AppId::new("nov.navigator") }
    fn title(&self) -> &str { "Navigator" }
    fn version(&self) -> Version { Version::new(1, 0, 0) }

    fn build(&self) -> View {
        let mut file_names: Vec<String> = self.files.iter().map(|f| {
            let icon = mime::icon(&f.name, f.is_dir);
            format!("{} {}", icon, f.name)
        }).collect();

        let file_view = match self.view_mode {
            ViewMode::List => View::list_view(file_names, self.selection.selected_ids.clone(), 100),
            ViewMode::Grid => View::grid_view(file_names, self.selection.selected_ids.clone(), 100),
        };

        View::window("Navigator")
            .child(View::toolbar()
                .child(View::row()
                    .spacing(8)
                    .child(View::button("⬆", ids::TOOLBAR_UP))
                    .child(View::button("New Folder", ids::TOOLBAR_NEW))
                    .child(View::spacer_flexible())
                    .child(View::button(if self.view_mode == ViewMode::List { "Grid View" } else { "List View" }, ids::VIEW_TOGGLE))
                )
            )
            .child(View::breadcrumb(&self.current_path, 200))
            .child(View::row()
                .child(View::sidebar()
                    .child(View::nav_item("Home", self.current_path == "/", ids::SIDEBAR_HOME))
                    .child(View::nav_item("Documents", self.current_path == "/docs", ids::SIDEBAR_DOCS))
                    .child(View::nav_item("Pictures", self.current_path == "/pics", ids::SIDEBAR_PICS))
                )
                .child(View::content()
                    .child(View::scroll().child(file_view))
                )
            )
    }

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::Clicked(id) => {
                match id.0 {
                    ids::SIDEBAR_HOME => { self.navigate("/"); return EventResult::Handled; }
                    ids::SIDEBAR_DOCS => { self.navigate("/docs"); return EventResult::Handled; }
                    ids::SIDEBAR_PICS => { self.navigate("/pics"); return EventResult::Handled; }
                    ids::TOOLBAR_UP => {
                        let mut p = self.current_path.clone();
                        while p.ends_with('/') { p.pop(); }
                        if let Some(idx) = p.rfind('/') {
                            p.truncate(if idx == 0 { 1 } else { idx });
                            self.navigate(&p);
                        } else {
                            self.navigate("/");
                        }
                        return EventResult::Handled;
                    }
                    ids::VIEW_TOGGLE => {
                        self.view_mode = if self.view_mode == ViewMode::List { ViewMode::Grid } else { ViewMode::List };
                        self.state.dirty = true;
                        return EventResult::Handled;
                    }
                    _ => {}
                }
            }
            AppEvent::OverlayClickAway => {
                self.context_menu_open = false;
                self.state.dirty = true;
                return EventResult::Handled;
            }
            _ => {}
        }
        EventResult::Ignored
    }
}

// ── Integration Boilerplate ───────────────────────────────────────────────────

use spin::Mutex;
use crate::novui::app::AppRunner;

pub static APP: Mutex<ExplorerApp> = Mutex::new(ExplorerApp::new_const());
pub static RUNNER: Mutex<Option<AppRunner>> = Mutex::new(None);
pub static EXPLORER: Mutex<ExplorerState> = Mutex::new(ExplorerState::new());

impl ExplorerApp {
    const fn new_const() -> Self {
        ExplorerApp {
            state: AppState::new_const(),
            current_path: String::new(),
            view_mode: ViewMode::List,
            selection: SelectionModel::new_const(),
            files: Vec::new(),
            context_menu_open: false,
        }
    }
}

impl SelectionModel {
    pub const fn new_const() -> Self {
        SelectionModel {
            selected_ids: Vec::new(),
            multi_select: false,
        }
    }
}

pub struct ExplorerState {
    pub visible: bool,
    pub win_id: Option<crate::wm::WinId>,
}

impl ExplorerState {
    pub const fn new() -> Self {
        ExplorerState { visible: false, win_id: None }
    }
    pub fn handle_key(&mut self, c: u8) {
        if c == 0x1B { close(); }
    }
}

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    let mut st = EXPLORER.lock();
    if st.visible { return Ok(crate::runtime::lifecycle::AppResult::Background); }
    st.visible = true;

    // First time init
    if RUNNER.lock().is_none() {
        *APP.lock() = ExplorerApp::new();
        *RUNNER.lock() = Some(AppRunner::new(APP.lock().id()));
    }

    let mut wm = crate::wm::WM.lock();
    st.win_id = Some(wm.open("Navigator", "nov.navigator", 680, 440));
    crate::ui::request_redraw();

    Ok(crate::runtime::lifecycle::AppResult::Background)
}

pub fn close() {
    let mut st = EXPLORER.lock();
    if !st.visible { return; }
    st.visible = false;
    if let Some(id) = st.win_id {
        crate::wm::WM.lock().close(id);
    }
    st.win_id = None;
    crate::ui::request_redraw();
}

pub fn is_visible() -> bool {
    EXPLORER.lock().visible
}

pub fn draw() {
    if !is_visible() { return; }
    let st = EXPLORER.lock();
    let id = st.win_id.unwrap();
    let wm = crate::wm::WM.lock();
    let win = match wm.get(id) {
        Some(w) => w.clone(),
        None => return,
    };
    drop(wm);

    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        let mut app = APP.lock();
        runner.frame(&mut *app);
    }
}

pub fn handle_click(mx: u32, my: u32) {
    if !is_visible() { return; }
    let st = EXPLORER.lock();
    let id = st.win_id.unwrap();
    let wm = crate::wm::WM.lock();
    let win = match wm.get(id) {
        Some(w) => w.clone(),
        None => return,
    };
    drop(wm);
    drop(st);

    if mx < win.content_x() as u32 || mx > (win.content_x() as u32 + win.content_w())
        || my < win.content_y() as u32 || my > (win.content_y() as u32 + win.content_h()) {
        return; // out of bounds
    }

    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        // Simple manual hit-testing for now
        let mut clicked_id = None;
        let sidebar_w = 200; // approximate
        let toolbar_h = 40;
        let cx = win.content_x() as u32;
        let cy = win.content_y() as u32;

        if mx < cx + sidebar_w {
            if my > cy + toolbar_h && my < cy + toolbar_h + 32 {
                clicked_id = Some(ids::SIDEBAR_HOME);
            } else if my > cy + toolbar_h + 32 && my < cy + toolbar_h + 64 {
                clicked_id = Some(ids::SIDEBAR_DOCS);
            } else if my > cy + toolbar_h + 64 && my < cy + toolbar_h + 96 {
                clicked_id = Some(ids::SIDEBAR_PICS);
            }
        } else if my < cy + toolbar_h {
            if mx > cx + sidebar_w && mx < cx + sidebar_w + 64 {
                clicked_id = Some(ids::TOOLBAR_UP);
            } else if mx > cx + win.content_w() - 100 {
                clicked_id = Some(ids::VIEW_TOGGLE);
            }
        }

        if let Some(id) = clicked_id {
            runner.dispatch(&mut *APP.lock(), AppEvent::Clicked(WidgetId(id)));
        }
    }
}
