use alloc::string::String;
use spin::Mutex;
use crate::novui::components::*;

pub struct ShowcaseApp {
    visible: bool,
}

pub static SHOWCASE: Mutex<ShowcaseApp> = Mutex::new(ShowcaseApp::new_const());

impl ShowcaseApp {
    pub const fn new_const() -> Self {
        Self { visible: false }
    }

    pub fn toggle(&mut self) {
        self.visible = !self.visible;
    }

    pub fn build_ui(&self) -> crate::novui::view::View {
        // Compose the Showcase application using the new M15 components and layouts
        
        let sidebar = Sidebar::new()
            .items(alloc::vec![
                Button::new().label("Core Components").build(),
                Button::new().label("Automotive Components").build(),
                Button::new().label("Layouts").build(),
            ])
            .build();

        let topbar = Panel::new().build(); // A simple panel for topbar

        // Core Components Demo
        let btn_demo = Button::new().variant(ButtonVariant::Primary).label("Primary Button").build();
        let card_demo = Card::new().title("Example Card").subtitle("Showcase").build();
        
        // Automotive Components Demo
        let rpm = RPMIndicator::new(9000).current_value(4500.0).build();
        let telemetry = TelemetryGraphBuilder::new().data_source("engine_temp").build();
        let vehicle = GarageCard::new().make_model_year("Nissan", "Skyline GT-R", 1999).build();
        let diagnostic = DiagnosticBadgeBuilder::new()
            .code("P0300")
            .description("Random Misfire")
            .severity(Severity::Critical)
            .build();

        let grid = GridStrategy::new().columns(12)
            .add(btn_demo).span(4).commit()
            .add(card_demo).span(4).commit()
            .add(rpm).span(4).commit()
            .add(telemetry).span(6).commit()
            .add(vehicle).span(6).commit()
            .add(diagnostic).span(12).commit()
            .build();

        let content = Panel::new().child(grid).build();

        // Wrap everything in the Workspace Strategy
        WorkspaceStrategy::new()
            .sidebar(sidebar)
            .topbar(topbar)
            .main_content(content)
            .build()
    }
}

pub fn draw() {
    let app = SHOWCASE.lock();
    if !app.visible { return; }
    
    // In the real system this would render the view tree returned by build_ui()
    // For M15 validation we just exercise the builders to ensure compilation and basic structural soundness.
    let _view_tree = app.build_ui();
}

pub fn handle_click(_mx: u32, _my: u32) {
    let mut app = SHOWCASE.lock();
    if !app.visible { return; }
    // Event routing here
}

pub fn is_visible() -> bool {
    SHOWCASE.lock().visible
}
