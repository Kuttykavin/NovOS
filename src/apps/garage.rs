use crate::novui::{app::{App, AppEvent, AppId, AppRunner, EventResult, WidgetId}, view::View};
use alloc::string::String;
use alloc::format;
use crate::timer;

const ID_BTN_CLOSE: u32 = 101;

pub struct GarageApp {
    rpm: u32,
    speed: u32,
    boost: i32,
    tick: usize,
}

impl GarageApp {
    pub const fn new_const() -> Self {
        GarageApp {
            rpm: 0,
            speed: 0,
            boost: 0,
            tick: 0,
        }
    }

    fn update_telemetry(&mut self) {
        self.tick += 1;
        
        let selected_opt = *crate::nov::SELECTED_VEHICLE.lock();
        let has_car = selected_opt.is_some();

        if has_car {
            let fluc = crate::ndl::components::SIN[(self.tick * 4) % 360] * 40 / 1000;
            self.rpm = (2100 + fluc) as u32;

            let speed_fluc = crate::ndl::components::SIN[(self.tick * 2) % 360] * 2 / 1000;
            self.speed = (65 + speed_fluc) as u32;

            let target_boost = *crate::obd::TARGET_BOOST_PSI.lock() as i32;
            let boost_fluc = crate::ndl::components::SIN[(self.tick * 6) % 360] * (target_boost * 4 / 14) / 1000;
            self.boost = target_boost + boost_fluc - 5;
        } else {
            self.rpm = 0;
            self.speed = 0;
            self.boost = -12;
        }
    }
}

impl App for GarageApp {
    fn id(&self) -> AppId {
        AppId::new("garage")
    }

    fn title(&self) -> &str {
        "GARAGE DASHBOARD"
    }

    fn build(&self) -> View {
        let rpm_pct = (self.rpm * 100 / 8000).min(100);
        let speed_pct = (self.speed * 100 / 180).min(100);
        
        let rpm_str = format!("RPM: {}", self.rpm);
        let speed_str = format!("SPEED: {} MPH", self.speed);
        let boost_str = format!("BOOST: {} PSI", self.boost);

        let content = View::column().padding(16).spacing(12)
            .child(View::heading("Telemetry").color(crate::ndl::accent()))
            .child(View::separator())
            
            .child(View::text(&rpm_str))
            .child(View::progress(rpm_pct, 80))
            
            .child(View::text(&speed_str))
            .child(View::progress(speed_pct, 90))
            
            .child(View::text(&boost_str))
            
            .child(View::spacer())
            .child(
                View::row().spacing(8)
                    .child(View::button("Close", ID_BTN_CLOSE))
            );

        content
    }

    fn on_event(&mut self, event: &AppEvent) -> EventResult {
        match event {
            AppEvent::Clicked(WidgetId(ID_BTN_CLOSE)) => {
                close();
                EventResult::Handled
            }
            AppEvent::Focused | AppEvent::Unfocused => {
                self.update_telemetry();
                EventResult::Rebuild
            }
            _ => EventResult::Ignored,
        }
    }
}

pub static APP: spin::Mutex<GarageApp> = spin::Mutex::new(GarageApp::new_const());
pub static RUNNER: spin::Mutex<Option<AppRunner>> = spin::Mutex::new(None);

pub fn open() -> Result<crate::runtime::lifecycle::AppResult, crate::runtime::lifecycle::RuntimeError> {
    if RUNNER.lock().is_some() {
        if let Some(ref r) = *RUNNER.lock() {
            if let Some(id) = r.win_id { crate::wm::focus(id); }
        }
        return Ok(crate::runtime::lifecycle::AppResult::Background);
    }
    let mut runner = AppRunner::new(AppId::new("nov.garage"));
    runner.open_window("Garage Dashboard", 400, 300);
    runner.mark_dirty();
    *RUNNER.lock() = Some(runner);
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
