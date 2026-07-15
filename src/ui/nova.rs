use alloc::vec::Vec;
use alloc::string::String;
use spin::Mutex;
use crate::ndl::{self, color, spacing, component};
use crate::ndl::typography::{self, TypeRole};
use crate::framebuffer::FB;

#[derive(Clone)]
pub struct NovaResult {
    pub kind:    ResultKind,
    pub title:   String,
    pub subtitle: String,
    pub action:  NovaAction,
}

#[derive(Clone, Copy, PartialEq)]
pub enum ResultKind {
    App,
    File,
    Setting,
    Vehicle,
    Command,
    NovAI,
}

#[derive(Clone)]
pub enum NovaAction {
    OpenApp(alloc::string::String),  // app_id
    OpenFile,
    RunCommand(&'static str),
    AskNOV,
}

impl ResultKind {
    pub fn icon(&self) -> &'static str {
        match self {
            ResultKind::App     => "A",
            ResultKind::File    => "F",
            ResultKind::Setting => "S",
            ResultKind::Vehicle => "G",
            ResultKind::Command => ">",
            ResultKind::NovAI   => "N",
        }
    }
}

pub struct NovaState {
    pub open:    bool,
    pub query:   String,
    pub results: Vec<NovaResult>,
    pub selected: usize,
}

impl NovaState {
    pub const fn new() -> Self {
        NovaState {
            open:     false,
            query:    String::new(),
            results:  Vec::new(),
            selected: 0,
        }
    }

    pub fn clear(&mut self) {
        self.query.clear();
        self.results.clear();
        self.selected = 0;
    }

    pub fn search(&mut self) {
        crate::serial::print("NOVA: search START\n");
        self.results.clear();
        self.selected = 0;
        let q = self.query.to_ascii_lowercase();

        if q.is_empty() {
            // Default: show all apps as suggestions dynamically
            for app in crate::runtime::registry::list_apps() {
                self.results.push(NovaResult {
                    kind:     ResultKind::App,
                    title:    app.name.clone(),
                    subtitle: String::from("Application"),
                    action:   NovaAction::OpenApp(app.id.clone()),
                });
            }
            self.results.push(NovaResult {
                kind:     ResultKind::NovAI,
                title:    String::from("Ask NOV..."),
                subtitle: String::from("Type a question for NOV AI"),
                action:   NovaAction::AskNOV,
            });
            return;
        }

        // Exact commands match
        if q == "shutdown" || q == "poweroff" {
            self.results.push(NovaResult {
                kind:     ResultKind::Command,
                title:    String::from("Shutdown System"),
                subtitle: String::from("Power off NovOS"),
                action:   NovaAction::RunCommand("shutdown"),
            });
        }
        if q == "reboot" || q == "restart" {
            self.results.push(NovaResult {
                kind:     ResultKind::Command,
                title:    String::from("Reboot System"),
                subtitle: String::from("Restart NovOS"),
                action:   NovaAction::RunCommand("reboot"),
            });
        }
        if q == "notify" {
            self.results.push(NovaResult {
                kind:     ResultKind::Command,
                title:    String::from("Test Notification"),
                subtitle: String::from("Trigger a test notification toast"),
                action:   NovaAction::RunCommand("notify"),
            });
        }
        if q.starts_with("workspace ") {
            if let Ok(ws) = q[10..].parse::<u8>() {
                self.results.push(NovaResult {
                    kind:     ResultKind::Command,
                    title:    alloc::format!("Switch to Workspace {}", ws),
                    subtitle: String::from("Change active workspace"),
                    action:   NovaAction::RunCommand("workspace"),
                });
            }
        }

        // Dynamic application search
        for app in crate::runtime::registry::list_apps() {
            let name_lower = app.name.to_ascii_lowercase();
            if name_lower.contains(&q.as_str()) {
                self.results.push(NovaResult {
                    kind:     ResultKind::App,
                    title:    app.name.clone(),
                    subtitle: String::from("Application"),
                    action:   NovaAction::OpenApp(app.id.clone()),
                });
            }
        }

        // Vehicle search
        let db = crate::nov::GARAGE.lock();
        for (i, car) in db.vehicles.iter().enumerate() {
            let haystack = alloc::format!("{} {} {}",
                car.year, car.make.to_ascii_lowercase(), car.model.to_ascii_lowercase());
            if haystack.contains(&q.as_str()) {
                self.results.push(NovaResult {
                    kind:     ResultKind::Vehicle,
                    title:    alloc::format!("{} {} {}", car.year, car.make, car.model),
                    subtitle: alloc::format!("{} | {} HP", car.status, car.hp),
                    action:   NovaAction::OpenApp(alloc::string::String::from("nov.garage")), // could pass vehicle ID
                });
            }
        }
        drop(db);

        // Always offer NOV AI at the bottom
        self.results.push(NovaResult {
            kind:     ResultKind::NovAI,
            title:    alloc::format!("Ask NOV: \"{}\"", self.query),
            subtitle: String::from("Get an answer from NOV AI"),
            action:   NovaAction::AskNOV,
        });
        crate::serial::print("NOVA: search END\n");
    }

    pub fn execute_selected(&mut self) {
        if self.selected >= self.results.len() { return; }
        let result = self.results[self.selected].clone();
        self.open = false;
        self.clear();
        
        // Restore focus to desktop
        crate::ui::input::FOCUS.lock().set_focus(crate::ui::input::FocusTarget::Desktop);

        match result.action {
            NovaAction::OpenApp(id) => {
                let _ = crate::runtime::lifecycle::launch_app(&id);
                crate::ui::request_redraw();
            }
            NovaAction::AskNOV => {
                // Route to NOV AI
                crate::ui::request_redraw();
            }
            NovaAction::OpenFile => {
                let _ = crate::apps::explorer::open();
                crate::ui::request_redraw();
            }
            NovaAction::RunCommand(cmd) => {
                if cmd == "notify" {
                    crate::platform::notify::post_with_action(
                        "Oil pressure slightly low",
                        crate::ncl::NotifPriority::Warning,
                        "Check Details",
                        crate::platform::notify::NotifAction::RunCommand("diagnose")
                    );
                    crate::ui::request_redraw();
                } else if cmd == "workspace" {
                    if let Ok(ws) = self.query[10..].parse::<u8>() {
                        crate::wm::set_workspace(ws);
                    }
                } else {
                    crate::serial::print("Nova Command: ");
                    crate::serial::print(cmd);
                    crate::serial::print("\n");
                }
            }
        }
    }
}

pub static STATE: Mutex<NovaState> = Mutex::new(NovaState::new());

pub fn open() {
    let mut s = STATE.lock();
    s.open = true;
    s.clear();
    s.search(); // Show defaults
    crate::ui::request_redraw();
    crate::ndl::sound::click();
}

pub fn close() {
    let mut s = STATE.lock();
    s.open = false;
    s.clear();
    crate::ui::request_redraw();
}

pub fn is_open() -> bool {
    STATE.lock().open
}

pub fn handle_key(c: u8) {
    crate::serial::print("NOVA: handle_key START\n");
    let mut s = STATE.lock();
    if !s.open { 
        crate::serial::print("NOVA: handle_key END (not open)\n");
        return; 
    }
    match c {
        0x1B => { 
            drop(s); 
            close(); 
            crate::ui::input::FOCUS.lock().set_focus(crate::ui::input::FocusTarget::Desktop);
        } // Esc
        b'\n' | b'\r' => { s.execute_selected(); }
        0x08 => {
            s.query.pop();
            s.search();
            crate::ui::request_redraw();
        }
        // Up arrow
        crate::ui::input::KEY_UP => {
            if s.selected > 0 { s.selected -= 1; }
            crate::ui::request_redraw();
        }
        // Down arrow
        crate::ui::input::KEY_DOWN => {
            if s.selected + 1 < s.results.len() { s.selected += 1; }
            crate::ui::request_redraw();
        }
        c if c >= 0x20 && c < 0x7F => {
            s.query.push(c as char);
            s.search();
            crate::ui::request_redraw();
        }
        _ => {}
    }
    crate::serial::print("NOVA: handle_key END\n");
}

pub fn draw() {
    let s = STATE.lock();
    if !s.open { return; }
    drop(s);

    let fb = FB.lock();
    if !fb.ready { return; }

    let sw = fb.width;
    let sh = fb.height;

    // Overlay — dim the background slightly
    for y in (0..sh).step_by(2) {
        fb.hline(0, y, sw, 0x00_03_03_05);
    }

    // Palette panel — centered, proportional
    let pw = sw.min(560);
    let ph = 380u32;
    let px = (sw - pw) / 2;
    let py = component::HEADER_H + spacing::LG;

    let acc = ndl::accent();

    // Panel background
    crate::ndl::draw_panel(&fb, px, py, pw, ph, color::SURFACE_2, acc);

    // Search input
    let input_y = py + spacing::MD;
    fb.fill_rect(px + 1, input_y, pw - 2, component::INPUT_H + spacing::SM, color::SURFACE_3);
    fb.hline(px + 1, input_y + component::INPUT_H + spacing::SM, pw - 2, acc);

    // Search icon
    typography::body(&fb, px + spacing::MD, input_y + spacing::XS, ">", acc);

    let s = STATE.lock();
    let query = s.query.clone();
    let selected = s.selected;
    let results = s.results.clone();
    drop(s);

    // Query text or placeholder
    let text_x = px + spacing::MD + TypeRole::Body.char_width() + spacing::SM;
    if query.is_empty() {
        typography::caption(&fb, text_x, input_y + spacing::XS,
            &crate::ncl::translate("Search Nova... apps, commands, vehicles"));
    } else {
        typography::body(&fb, text_x, input_y + spacing::XS, &query, color::TEXT_PRIMARY);
        // Cursor
        let cx = text_x + query.len() as u32 * TypeRole::Body.char_width();
        fb.vline(cx, input_y + spacing::XS, TypeRole::Body.char_height(), acc);
    }

    // Results
    let results_y = input_y + component::INPUT_H + spacing::SM + spacing::SM;
    let row_h = TypeRole::Body.line_height() + TypeRole::Caption.line_height() + spacing::SM;

    for (i, result) in results.iter().take(7).enumerate() {
        let ry = results_y + i as u32 * row_h;
        let is_selected = i == selected;

        let bg = if is_selected { color::SURFACE_3 } else { color::TRANSPARENT };
        if is_selected {
            fb.fill_rect(px + 1, ry, pw - 2, row_h, color::SURFACE_3);
            fb.fill_rect(px + 1, ry, 3, row_h, acc);
        }

        // Kind icon
        let icon_col = match result.kind {
            ResultKind::App     => acc,
            ResultKind::Vehicle => color::SUCCESS,
            ResultKind::NovAI   => color::WARNING,
            ResultKind::File    => color::TEXT_SECONDARY,
            ResultKind::Command => color::WARNING,
            _                   => color::TEXT_SECONDARY,
        };
        fb.fill_rect(px + spacing::MD + 2, ry + spacing::XS, 18, 18,
            if is_selected { color::SURFACE_2 } else { color::SURFACE_1 });
        typography::caption(&fb, px + spacing::MD + 6, ry + spacing::XS + 1,
            result.kind.icon());

        typography::body(&fb, px + spacing::MD + 28, ry + spacing::XS,
            &result.title,
            if is_selected { color::TEXT_PRIMARY } else { color::TEXT_PRIMARY });
        typography::caption(&fb, px + spacing::MD + 28,
            ry + TypeRole::Body.line_height() + spacing::XS,
            &result.subtitle);
    }

    // Footer
    let footer_y = py + ph - component::STATUSBAR_H;
    fb.fill_rect(px, footer_y, pw, component::STATUSBAR_H, color::SURFACE_3);
    fb.hline(px, footer_y, pw, color::BORDER_SUBTLE);
    typography::caption(&fb, px + spacing::MD, footer_y + spacing::XS,
        "Enter to run  ·  Esc to close  ·  Arrows to navigate");
}
