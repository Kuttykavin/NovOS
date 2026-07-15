//! NovOS Terminal — M8.1 Interactive Core
//!
//! NovUI App. RFC-0005 + RFC-0006 compliant.
//!
//! M8.1 scope (exactly):
//!   - Typing characters into input line
//!   - Cursor position tracking
//!   - Backspace to delete
//!   - Enter to submit command
//!   - Command history (Up/Down arrows)
//!   - Prompt shows current path via ALE
//!   - Output lines scrolled up when full
//!
//! M8.2 (next): scrolling, ANSI colors, resize handling
//! M8.3 (future): task dispatcher, PTY integration

use crate::novui::app::{App, AppEvent, AppId, AppRunner, EventResult, Version, WidgetId};
use crate::novui::view::View;
use crate::novui::state::AppState;
use crate::ndl::{self, color};
use crate::ncl;
use alloc::string::{String, ToString};
use alloc::vec::Vec;
use alloc::format;
use spin::Mutex;

// ── Terminal constants ────────────────────────────────────────────────────────

const MAX_LINES:    usize = 200;  // scrollback buffer
const MAX_INPUT:    usize = 256;  // max input line length
const MAX_HISTORY:  usize = 50;   // command history entries
const VISIBLE_ROWS: usize = 20;   // visible rows in window

// ── Widget IDs ────────────────────────────────────────────────────────────────
mod ids {
    pub const INPUT_LINE: u32 = 1;
}

// ── Terminal line ─────────────────────────────────────────────────────────────

#[derive(Clone)]
struct Segment {
    text:  String,
    color: u32,
}

#[derive(Clone)]
struct Line {
    segments: Vec<Segment>,
}

impl Line {
    fn new() -> Self {
        Line { segments: Vec::new() }
    }
    
    fn push(&mut self, text: &str, color: u32) {
        if !text.is_empty() {
            self.segments.push(Segment { text: String::from(text), color });
        }
    }
}

// ── Terminal App ──────────────────────────────────────────────────────────────

pub struct TerminalApp {
    // Output buffer
    lines:    Vec<Line>,
    scroll:   usize,      // top visible line index
    visible_rows: u32,
    window_h: u32,

    // Input
    input:    String,
    cursor:   usize,      // byte position in input

    // History
    history:  Vec<String>,
    hist_idx: Option<usize>, // None = not browsing history

    // Focus
    focused: bool,
}

impl TerminalApp {
    pub const fn new_const() -> Self {
        TerminalApp {
            lines:    Vec::new(),
            scroll:   0,
            visible_rows: VISIBLE_ROWS as u32,
            window_h: 420,
            input:    String::new(),
            cursor:   0,
            history:  Vec::new(),
            hist_idx: None,
            focused:  true,
        }
    }

    // ── Output ────────────────────────────────────────────────────────────────

    fn push(&mut self, text: &str, default_col: u32) {
        let mut current_color = default_col;
        let mut current_line = Line::new();
        let mut visual_len = 0;
        
        let mut push_segment = |text_seg: &str, color: u32, lines: &mut Vec<Line>, cur_line: &mut Line, v_len: &mut usize| {
            let mut remaining = text_seg;
            while !remaining.is_empty() {
                let space_left = 72usize.saturating_sub(*v_len);
                if space_left == 0 {
                    lines.push(cur_line.clone());
                    *cur_line = Line::new();
                    *v_len = 0;
                    continue;
                }
                let mut char_count = 0;
                let mut split = 0;
                for (i, _) in remaining.char_indices() {
                    if char_count == space_left {
                        split = i;
                        break;
                    }
                    char_count += 1;
                }
                if split == 0 && char_count <= space_left {
                    split = remaining.len();
                }
                
                let (chunk, rest) = remaining.split_at(split);
                cur_line.push(chunk, color);
                *v_len += chunk.chars().count();
                remaining = rest;
            }
        };

        let mut i = 0;
        let bytes = text.as_bytes();
        let mut segment_start = 0;

        while i < bytes.len() {
            if bytes[i] == 0x1B && i + 1 < bytes.len() && bytes[i+1] == b'[' {
                if i > segment_start {
                    push_segment(&text[segment_start..i], current_color, &mut self.lines, &mut current_line, &mut visual_len);
                }
                i += 2;
                let mut code_str = String::new();
                while i < bytes.len() && (bytes[i] >= b'0' && bytes[i] <= b'9' || bytes[i] == b';') {
                    code_str.push(bytes[i] as char);
                    i += 1;
                }
                if i < bytes.len() && bytes[i] == b'm' {
                    for code in code_str.split(';') {
                        match code {
                            "0" => current_color = default_col,
                            "30" => current_color = color::SURFACE_0,
                            "31" => current_color = color::DANGER,
                            "32" => current_color = color::SUCCESS,
                            "33" => current_color = color::WARNING,
                            "34" => current_color = ndl::accent(),
                            "35" => current_color = 0xFF_FF_44_FF,
                            "36" => current_color = 0xFF_44_FF_FF,
                            "37" => current_color = color::TEXT_PRIMARY,
                            "90" => current_color = color::TEXT_SECONDARY,
                            _ => {}
                        }
                    }
                    i += 1;
                }
                segment_start = i;
            } else {
                i += 1;
            }
        }
        
        if segment_start < text.len() {
            push_segment(&text[segment_start..], current_color, &mut self.lines, &mut current_line, &mut visual_len);
        }
        
        if !current_line.segments.is_empty() || text.is_empty() {
            self.lines.push(current_line);
        }
        
        // Keep scrollback bounded
        if self.lines.len() > MAX_LINES {
            self.lines.remove(0);
        }
        // Auto-scroll to bottom
        self.scroll_to_bottom();
    }

    fn scroll_to_bottom(&mut self) {
        self.scroll = self.lines.len().saturating_sub(self.visible_rows as usize);
    }

    // ── Input ─────────────────────────────────────────────────────────────────

    fn insert_char(&mut self, c: char) {
        if self.input.len() < MAX_INPUT {
            self.input.insert(self.cursor, c);
            self.cursor += c.len_utf8();
            self.hist_idx = None;
        }
    }

    fn backspace(&mut self) {
        if self.cursor > 0 {
            // Find previous char boundary
            let mut prev = self.cursor - 1;
            while prev > 0 && !self.input.is_char_boundary(prev) {
                prev -= 1;
            }
            self.input.drain(prev..self.cursor);
            self.cursor = prev;
            self.hist_idx = None;
        }
    }

    fn submit(&mut self) -> String {
        let cmd = self.input.trim().to_string();
        // Add to history if non-empty and not duplicate of last
        if !cmd.is_empty() {
            if self.history.last().map(|s| s != &cmd).unwrap_or(true) {
                self.history.push(cmd.clone());
                if self.history.len() > MAX_HISTORY {
                    self.history.remove(0);
                }
            }
        }
        self.input.clear();
        self.cursor = 0;
        self.hist_idx = None;
        cmd
    }

    fn history_up(&mut self) {
        if self.history.is_empty() { return; }
        let new_idx = match self.hist_idx {
            None    => self.history.len() - 1,
            Some(0) => 0,
            Some(i) => i - 1,
        };
        self.hist_idx = Some(new_idx);
        self.input    = self.history[new_idx].clone();
        self.cursor   = self.input.len();
    }

    fn history_down(&mut self) {
        match self.hist_idx {
            None => {}
            Some(i) if i + 1 >= self.history.len() => {
                self.hist_idx = None;
                self.input.clear();
                self.cursor = 0;
            }
            Some(i) => {
                let new_idx = i + 1;
                self.hist_idx = Some(new_idx);
                self.input    = self.history[new_idx].clone();
                self.cursor   = self.input.len();
            }
        }
    }

    // ── Command execution ─────────────────────────────────────────────────────
    // Terminal executes commands through the NOV shell engine

    fn execute(&mut self, cmd: &str) {
        let path = crate::fs::CURRENT_PATH.lock().clone();
        let prompt = format!("{}@novos:{} > {}", "user", path, cmd);
        self.push(&prompt, ndl::accent());

        if cmd.is_empty() { return; }

        // Execute through the NOV shell engine.
        // We call Shell::process() on a temporary shell instance,
        // then read its output lines back into our terminal buffer.
        // This reuses all existing commands without duplication. (Engineering Rule 4)
        let mut temp_shell = crate::ui::shell::Shell::new();
        temp_shell.process(cmd);

        // Drain output lines from the temp shell into our terminal
        for i in 0..temp_shell.line_count() {
            let (text, col) = temp_shell.get_line(i);
            self.push(text, col);
        }
    }

    // ── View ──────────────────────────────────────────────────────────────────

    fn build_output(&self) -> View {
        let visible: Vec<View> = self.lines
            .iter()
            .skip(self.scroll)
            .take(self.visible_rows as usize)
            .map(|line| {
                let mut row = View::row().spacing(0);
                for seg in &line.segments {
                    row = row.child(View::text(&seg.text).color(seg.color));
                }
                row
            })
            .collect();

        if visible.is_empty() {
            View::column().padding(8)
                .child(View::caption(
                    &ncl::translate("Type 'help' for available commands.")))
        } else {
            View::column().spacing(2).padding(8).children(visible)
        }
    }

    fn build_input_line(&self) -> View {
        let path = crate::fs::CURRENT_PATH.lock().clone();
        let prompt = format!("{}@novos:{} > ", "user", path);
        let display = format!("{}{}", prompt, self.input);

        View::row()
            .spacing(0)
            .child(View::text(&display).with_id(ids::INPUT_LINE))
    }
}

// ── App Trait ─────────────────────────────────────────────────────────────────

impl App for TerminalApp {
    fn id(&self)      -> AppId  { AppId::new("nov.terminal") }
    fn title(&self)   -> &str   { "Terminal" }
    fn version(&self) -> Version { Version::V1_0_0 }
    fn window_size(&self) -> (u32, u32) { (620, 420) }
    fn min_window_size(&self) -> (u32, u32) { (400, 240) }

    fn build(&self) -> View {
        View::column()
            .fill_w()
            .fill_h()
            .spacing(0)
            // Output area — fills available space
            .child(View::content()
                .fill_w()
                .fill_h()
                .child(self.build_output()))
            // Separator
            .child(View::separator())
            // Input line — always at bottom
            .child(View::row()
                .padding(8)
                .fill_w()
                .height(32)
                .child(self.build_input_line()))
    }

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::KeyPressed(c) => self.handle_key(*c),
            AppEvent::Focused       => { self.focused = true;  EventResult::Rebuild }
            AppEvent::Unfocused     => { self.focused = false; EventResult::Rebuild }
            AppEvent::CloseRequested => { close(); EventResult::Handled }
            AppEvent::Resized { w: _, h } => {
                self.window_h = *h;
                // input area is roughly 32px height + padding (8 + 8). 
                // Body char height is 16.
                // visible_rows = (h - 48) / 16
                self.visible_rows = h.saturating_sub(48) / 16;
                // clamp scroll
                self.scroll_to_bottom();
                EventResult::Rebuild
            }
            _ => EventResult::Ignored,
        }
    }

    fn on_launch(&mut self) {
        self.push("NovOS Terminal", ndl::accent());
        self.push(
            &format!("NovUI {} | {} | {}",
                "1.0.0",
                crate::ndl::principles::version(),
                ncl::current_level().name()),
            color::TEXT_SECONDARY);
        self.push("Type 'help' for commands. Up/Down for history.", color::TEXT_TERTIARY);
        self.push("", color::TEXT_TERTIARY);
    }

    fn shutdown(&mut self) {
        crate::ndl::sound::window_close();
    }
}

impl TerminalApp {
    fn handle_key(&mut self, c: u8) -> EventResult {
        match c {
            // Enter — submit command
            0x0D => {
                let cmd = self.submit();
                self.execute(&cmd);
                EventResult::Rebuild
            }

            // Backspace
            0x08 => {
                self.backspace();
                EventResult::Rebuild
            }

            // Up arrow (scancode 0x48 in our keyboard driver = 0x11 remapped)
            0x11 => {
                self.history_up();
                EventResult::Rebuild
            }

            // Down arrow (0x12 remapped)
            0x12 => {
                self.history_down();
                EventResult::Rebuild
            }

            // Page Up — scroll output
            0x49 => {
                self.scroll = self.scroll.saturating_sub(self.visible_rows as usize / 2);
                EventResult::Rebuild
            }

            // Page Down — scroll output
            0x51 => {
                let max = self.lines.len().saturating_sub(self.visible_rows as usize);
                self.scroll = (self.scroll + self.visible_rows as usize / 2).min(max);
                EventResult::Rebuild
            }

            // Escape — clear input
            0x1B => {
                self.input.clear();
                self.cursor = 0;
                self.hist_idx = None;
                EventResult::Rebuild
            }

            // Printable ASCII
            0x20..=0x7E => {
                self.insert_char(c as char);
                EventResult::Rebuild
            }

            _ => EventResult::Ignored,
        }
    }

    pub fn push_output(&mut self, text: &str, col: u32) {
        self.push(text, col);
    }
}

// ── Runtime ───────────────────────────────────────────────────────────────────

pub static APP:    Mutex<TerminalApp>       = Mutex::new(TerminalApp::new_const());
pub static RUNNER: Mutex<Option<AppRunner>> = Mutex::new(None);

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    if RUNNER.lock().is_some() {
        if let Some(ref r) = *RUNNER.lock() {
            if let Some(id) = r.win_id { crate::wm::focus(id); }
        }
        return Ok(crate::runtime::lifecycle::AppResult::Background);
    }
    let mut runner = AppRunner::new(AppId::new("nov.terminal"));
    runner.open_window("Terminal", 600, 400);
    runner.mark_dirty();
    *RUNNER.lock() = Some(runner);
    APP.lock().on_launch();
    crate::ui::request_redraw();
    Ok(crate::runtime::lifecycle::AppResult::Background)
}

pub fn close() {
    if let Some(ref mut r) = *RUNNER.lock() {
        r.close_window();
    }
    *RUNNER.lock() = None;
    crate::ui::request_redraw();
}

pub fn is_visible() -> bool { RUNNER.lock().is_some() }

pub fn draw() {
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        runner.frame(&mut *APP.lock());
    }
}

pub fn handle_key(c: u8) {
    let mut runner_lock = RUNNER.lock();
    if let Some(ref mut runner) = *runner_lock {
        runner.handle_key(&mut *APP.lock(), c);
        crate::ui::request_redraw();
    }
}

pub fn handle_click(_mx: u32, _my: u32) {}
