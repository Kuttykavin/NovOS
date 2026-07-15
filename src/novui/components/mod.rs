//! NovUI 2.0 Components
//!
//! Reusable, production-quality UI components built with the Builder pattern.

pub mod button;
pub mod card;
pub mod window;
pub mod panel;
pub mod sidebar;
pub mod dialog;
pub mod tabs;
pub mod menu;
pub mod gauge;
pub mod telemetry;
pub mod vehicle;
pub mod timeline;
pub mod part;
pub mod diagnostic;
pub mod strategy;
pub mod grid;
pub mod split;
pub mod dashboard;
pub mod workspace;
pub mod widget_layout;
pub mod dock;

// Re-export common structures for easier access
pub use button::{Button, ButtonVariant, ButtonSize, ButtonBuilder};
pub use card::{Card, CardStyle, CardBuilder};
pub use window::{Window, WindowBuilder};
pub use panel::{Panel, PanelBuilder};
pub use sidebar::{Sidebar, SidebarBuilder};
pub use dialog::{Dialog, DialogBuilder, Toast, ToastBuilder, ToastType};
pub use tabs::{Tabs, TabsBuilder};
pub use menu::{Menu, MenuBuilder, MenuItem};

// Automotive Re-exports
pub use gauge::{GaugeBuilder, GaugeStyle, RPMIndicator, SpeedDial, FuelGauge};
pub use telemetry::{TelemetryGraphBuilder, GraphType};
pub use vehicle::{VehicleCardBuilder, GarageCard};
pub use timeline::{TimelineBuilder, BuildTimelineBuilder};
pub use part::{PartCardBuilder, PartCondition};
pub use diagnostic::{DiagnosticBadgeBuilder, Severity};

// Layout Re-exports
pub use strategy::{LayoutStrategy, LayoutState, LayoutTransition};
pub use grid::{GridStrategy, GridChildBuilder};
pub use split::SplitStrategy;
pub use dashboard::{DashboardStrategy, DashboardZone, DashboardMode};
pub use workspace::WorkspaceStrategy;
pub use widget_layout::{WidgetStrategy, WidgetSize};
pub use dock::{DockStrategy, DockPosition, ApplicationRegistry};
