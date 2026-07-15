use crate::novui::view::{View, ViewKind};
use super::strategy::{LayoutStrategy, LayoutState, LayoutTransition};

pub struct WorkspaceStrategy {
    sidebar: Option<View>,
    topbar: Option<View>,
    main_content: Option<View>,
    inspector_panel: Option<View>,
    state: LayoutState,
    transition: LayoutTransition,
}

impl WorkspaceStrategy {
    pub fn new() -> Self {
        Self {
            sidebar: None,
            topbar: None,
            main_content: None,
            inspector_panel: None,
            state: LayoutState::Normal,
            transition: LayoutTransition::Instant,
        }
    }

    pub fn sidebar(mut self, view: View) -> Self {
        self.sidebar = Some(view);
        self
    }

    pub fn topbar(mut self, view: View) -> Self {
        self.topbar = Some(view);
        self
    }

    pub fn main_content(mut self, view: View) -> Self {
        self.main_content = Some(view);
        self
    }

    pub fn inspector_panel(mut self, view: Option<View>) -> Self {
        self.inspector_panel = view;
        self
    }
}

impl LayoutStrategy for WorkspaceStrategy {
    fn state(mut self, state: LayoutState) -> Self {
        self.state = state;
        self
    }

    fn transition(mut self, transition: LayoutTransition) -> Self {
        self.transition = transition;
        self
    }

    fn build(self) -> View {
        let mut main_row = View::row().fill_h().fill_w();
        
        if let Some(mut sb) = self.sidebar {
            sb.layout.fill_height = true;
            main_row = main_row.child(sb);
        }

        let mut center_col = View::column().fill_h().fill_w();
        if let Some(tb) = self.topbar {
            center_col = center_col.child(tb);
        }
        if let Some(mut mc) = self.main_content {
            mc.layout.fill_height = true;
            mc.layout.fill_width = true;
            center_col = center_col.child(mc);
        }
        main_row = main_row.child(center_col);

        if let Some(mut insp) = self.inspector_panel {
            insp.layout.fill_height = true;
            main_row = main_row.child(insp);
        }

        main_row
    }
}
