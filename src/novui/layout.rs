//! NovUI — Layout Engine
//!
//! The layout engine computes positions and sizes for every view node.
//! Apps never set x/y coordinates. They say Column/Row/Padding/Fill.
//! The engine resolves them into concrete rects.
//!
//! No hardcoded positions anywhere in NovUI.

use alloc::vec::Vec;
use alloc::vec;
use crate::novui::view::{View, ViewKind};
use crate::ndl::spacing;

// ── Layout Specification ──────────────────────────────────────────────────────
// Set on each View node to guide the layout engine.

#[derive(Clone)]
pub struct LayoutSpec {
    pub padding:      u32,
    pub spacing:      u32,
    pub fill_width:   bool,
    pub fill_height:  bool,
    pub fixed_w:      Option<u32>,
    pub fixed_h:      Option<u32>,
    pub min_w:        u32,
    pub min_h:        u32,
}

impl Default for LayoutSpec {
    fn default() -> Self {
        LayoutSpec {
            padding:     0,
            spacing:     spacing::SM,
            fill_width:  false,
            fill_height: false,
            fixed_w:     None,
            fixed_h:     None,
            min_w:       0,
            min_h:       0,
        }
    }
}

// ── Computed Rect ─────────────────────────────────────────────────────────────
// The output of the layout pass — concrete pixel position and size.

#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub x: u32,
    pub y: u32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        Rect { x, y, w, h }
    }
    pub fn zero() -> Self { Rect::new(0, 0, 0, 0) }

    pub fn inner(&self, padding: u32) -> Self {
        Rect {
            x: self.x + padding,
            y: self.y + padding,
            w: self.w.saturating_sub(padding * 2),
            h: self.h.saturating_sub(padding * 2),
        }
    }
}

// ── Laid-out node ─────────────────────────────────────────────────────────────
// The view tree after layout — every node has a resolved Rect.

pub struct LayoutNode {
    pub rect:     Rect,
    pub view_kind: &'static str,  // debug label
    pub widget_id: u32,
    pub children: Vec<LayoutNode>,
    // The original widget (for rendering)
    pub widget:   Option<crate::novui::widget::Widget>,
}

// ── Layout Context ────────────────────────────────────────────────────────────

pub struct LayoutContext {
    pub x:   u32,
    pub y:   u32,
    pub w:   u32,
    pub h:   u32,
    next_id: u32,
}

impl LayoutContext {
    pub fn new(x: u32, y: u32, w: u32, h: u32) -> Self {
        LayoutContext { x, y, w, h, next_id: 1 }
    }

    pub fn alloc_id(&mut self) -> u32 {
        let id = self.next_id;
        self.next_id += 1;
        id
    }

    pub fn constrained(&self, x: u32, y: u32, w: u32, h: u32) -> Self {
        LayoutContext { x, y, w, h, next_id: self.next_id }
    }
}

// ── Layout Engine ─────────────────────────────────────────────────────────────

pub fn compute(view: &View, ctx: &mut LayoutContext) -> LayoutNode {
    let rect = Rect::new(ctx.x, ctx.y, ctx.w, ctx.h);
    layout_node(view, rect, ctx)
}

fn layout_node(view: &View, available: Rect, ctx: &mut LayoutContext) -> LayoutNode {
    let id  = if view.id != 0 { view.id } else { ctx.alloc_id() };
    let pad = view.layout.padding;
    let inner = available.inner(pad);

    // Determine concrete rect for this node
    let node_rect = if let Some(fw) = view.layout.fixed_w {
        let fh = view.layout.fixed_h.unwrap_or(inner.h);
        Rect::new(inner.x, inner.y, fw.min(inner.w), fh.min(inner.h))
    } else {
        inner
    };

    match &view.kind {
        ViewKind::Column => layout_column(view, node_rect, ctx, id),
        ViewKind::Row    => layout_row(view, node_rect, ctx, id),
        ViewKind::Stack  => layout_stack(view, node_rect, ctx, id),
        ViewKind::Sidebar => layout_sidebar(view, node_rect, ctx, id),
        ViewKind::Toolbar => layout_toolbar(view, node_rect, ctx, id),
        ViewKind::Content => layout_column(view, node_rect, ctx, id),
        ViewKind::StatusBar => layout_statusbar(view, node_rect, ctx, id),
        ViewKind::Window(_) => layout_column(view, node_rect, ctx, id),
        ViewKind::Pad(_) => {
            let children = if let Some(child) = view.children.first() {
                vec![layout_node(child, node_rect, ctx)]
            } else {
                Vec::new()
            };
            make_node(node_rect, id, "Pad", children, None)
        }
        ViewKind::Center => {
            let children = if let Some(child) = view.children.first() {
                // Measure child first (simplified — use available for now)
                vec![layout_node(child, node_rect, ctx)]
            } else {
                Vec::new()
            };
            make_node(node_rect, id, "Center", children, None)
        }
        ViewKind::Spacer => {
            make_node(node_rect, id, "Spacer", Vec::new(), None)
        }
        ViewKind::Scroll => layout_scroll(view, node_rect, ctx, id),
        ViewKind::Widget => {
            // Leaf node — size depends on widget type
            let h = widget_natural_height(&view.widget);
            let w = if view.layout.fill_width { node_rect.w } else {
                widget_natural_width(&view.widget, node_rect.w)
            };
            let rect = Rect::new(node_rect.x, node_rect.y, w, h);
            let widget = view.widget.as_ref().map(|_| {
                // We don't clone widget, we reconstruct from the view
                // For now pass through as None — render will re-read view
                None::<crate::novui::widget::Widget>
            }).flatten();
            make_node(rect, id, "Widget", Vec::new(), None)
        }
    }
}

fn layout_column(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    let spacing = view.layout.spacing;
    let mut cy = rect.y;
    let mut children = Vec::new();
    let count = view.children.len();

    // Count fill-height children
    let fill_count = view.children.iter()
        .filter(|c| c.layout.fill_height).count() as u32;

    // Measure fixed-height children first
    let fixed_h_total: u32 = view.children.iter()
        .filter(|c| !c.layout.fill_height)
        .map(|c| widget_natural_height(&c.widget))
        .sum::<u32>()
        + if count > 1 { spacing * (count as u32 - 1) } else { 0 };

    let flex_h = if fill_count > 0 {
        rect.h.saturating_sub(fixed_h_total) / fill_count
    } else { 0 };

    for child in &view.children {
        let ch = if child.layout.fill_height { flex_h }
                 else { widget_natural_height(&child.widget).min(rect.h.saturating_sub(cy - rect.y)) };
        let cw = if child.layout.fill_width { rect.w }
                 else { widget_natural_width(&child.widget, rect.w) };

        let child_rect = Rect::new(rect.x, cy, cw, ch);
        let mut child_ctx = ctx.constrained(rect.x, cy, cw, ch);
        children.push(layout_node(child, child_rect, &mut child_ctx));
        cy += ch + spacing;
    }

    make_node(rect, id, "Column", children, None)
}

fn layout_row(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    let spacing = view.layout.spacing;
    let mut cx = rect.x;
    let mut children = Vec::new();
    let count = view.children.len();

    let fill_count = view.children.iter()
        .filter(|c| c.layout.fill_width).count() as u32;

    let fixed_w_total: u32 = view.children.iter()
        .filter(|c| !c.layout.fill_width)
        .map(|c| c.layout.fixed_w.unwrap_or(100))
        .sum::<u32>()
        + if count > 1 { spacing * (count as u32 - 1) } else { 0 };

    let flex_w = if fill_count > 0 {
        rect.w.saturating_sub(fixed_w_total) / fill_count
    } else { 0 };

    for child in &view.children {
        let cw = if child.layout.fill_width { flex_w }
                 else { child.layout.fixed_w.unwrap_or(120).min(rect.w.saturating_sub(cx - rect.x)) };
        let ch = if child.layout.fill_height { rect.h }
                 else { widget_natural_height(&child.widget) };

        let child_rect = Rect::new(cx, rect.y, cw, ch);
        let mut child_ctx = ctx.constrained(cx, rect.y, cw, ch);
        children.push(layout_node(child, child_rect, &mut child_ctx));
        cx += cw + spacing;
    }

    make_node(rect, id, "Row", children, None)
}

fn layout_stack(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    let children = view.children.iter()
        .map(|c| layout_node(c, rect, ctx))
        .collect();
    make_node(rect, id, "Stack", children, None)
}

fn layout_scroll(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    // ScrollView lays out its child with unbounded height (e.g. 10000)
    let child_rect = Rect::new(rect.x, rect.y, rect.w, 10000);
    let mut child_ctx = ctx.constrained(rect.x, rect.y, rect.w, 10000);
    let mut children = Vec::new();
    for child in &view.children {
        children.push(layout_node(child, child_rect, &mut child_ctx));
    }
    make_node(rect, id, "Scroll", children, None)
}

fn layout_sidebar(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    // Sidebar is a fixed-width column on the left
    let sw = crate::ndl::component::SIDEBAR_W.min(rect.w / 3);
    let sidebar_rect = Rect::new(rect.x, rect.y, sw, rect.h);
    layout_column(view, sidebar_rect, ctx, id)
}

fn layout_toolbar(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    // Toolbar is a fixed-height row at the top
    let th = crate::ndl::component::BTN_H + crate::ndl::spacing::SM;
    let toolbar_rect = Rect::new(rect.x, rect.y, rect.w, th);
    layout_row(view, toolbar_rect, ctx, id)
}

fn layout_statusbar(view: &View, rect: Rect, ctx: &mut LayoutContext, id: u32) -> LayoutNode {
    let sh = crate::ndl::component::STATUSBAR_H;
    let bar_rect = Rect::new(rect.x, rect.y + rect.h.saturating_sub(sh), rect.w, sh);
    layout_row(view, bar_rect, ctx, id)
}

fn make_node(rect: Rect, id: u32, kind: &'static str,
             children: Vec<LayoutNode>,
             widget: Option<crate::novui::widget::Widget>) -> LayoutNode {
    LayoutNode { rect, view_kind: kind, widget_id: id, children, widget }
}

// ── Natural sizes ─────────────────────────────────────────────────────────────

fn widget_natural_height(widget: &Option<crate::novui::widget::Widget>) -> u32 {
    use crate::ndl::{component, spacing};
    use crate::ndl::typography::TypeRole;
    match widget {
        None => 0,
        Some(w) => {
            use crate::novui::widget::WidgetKind;
            match &w.kind {
                WidgetKind::Button { .. }      => component::BTN_H,
                WidgetKind::NavItem { .. }     => component::BTN_H + spacing::XS,
                WidgetKind::Toggle { .. }      => component::BTN_H,
                WidgetKind::Input { .. }       => component::INPUT_H,
                WidgetKind::Text { role, .. }  => role.to_ndl().line_height(),
                WidgetKind::Card { .. }        => 64,
                WidgetKind::Progress { .. }    => 14,
                WidgetKind::Status { .. }      => TypeRole::Body.line_height(),
                WidgetKind::Label { .. }       => TypeRole::Body.line_height(),
                WidgetKind::SectionHeader {..} => TypeRole::Body.line_height() + spacing::XS,
                WidgetKind::Separator          => 1,
                WidgetKind::Spacer             => spacing::MD,
                WidgetKind::ListView { items, .. } => (items.len() as u32 * 24).max(64),
                WidgetKind::GridView { items, .. } => {
                    let cols = (800 / 64).max(1);
                    let rows = (items.len() as u32 + cols - 1) / cols;
                    (rows * 64).max(64)
                },
                WidgetKind::TreeView { items, .. } => (items.len() as u32 * 24).max(64),
                WidgetKind::Breadcrumb { .. } => 24,
                WidgetKind::Toolbar { .. } => component::BTN_H + spacing::SM,
                WidgetKind::ContextMenu { actions } => (actions.len() as u32 * 20) + 8,
                WidgetKind::SplitView { .. } => 800,
            }
        }
    }
}

fn widget_natural_width(widget: &Option<crate::novui::widget::Widget>, max: u32) -> u32 {
    use crate::ndl::{component, spacing};
    use crate::ndl::typography::TypeRole;
    match widget {
        None => max,
        Some(w) => {
            use crate::novui::widget::WidgetKind;
            match &w.kind {
                WidgetKind::Button { label, .. } =>
                    (label.len() as u32 * TypeRole::Body.char_width() + spacing::MD * 2).max(80),
                WidgetKind::NavItem { label, .. } => max,
                WidgetKind::Toggle { .. }  => max,
                WidgetKind::Input { .. }   => max,
                WidgetKind::Text { content, role, color: _ } =>
                    (content.len() as u32 * role.to_ndl().char_width()).min(max),
                WidgetKind::Card { .. }    => max,
                WidgetKind::Progress { .. }=> max,
                _                          => max,
            }
        }
    }
}
