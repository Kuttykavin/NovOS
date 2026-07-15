//! NovUI — Renderer
//!
//! The renderer reads a LayoutNode tree and paints it to a Canvas.
//! It never computes positions — layout already did that.
//! It only decides HOW each node looks based on NDL rules.
//!
//! The renderer reads widget kind + widget state → picks NDL component → paints.

use crate::novui::layout::LayoutNode;
use crate::platform::renderer::Canvas;
use crate::novui::widget::WidgetKind;
use crate::novui::state::WidgetState;
use alloc::string::String;
use crate::ndl::{self, color, spacing};
use crate::ndl::typography::{self, TypeRole};
use crate::ndl::components::{self, Context};

/// Paint a fully laid-out node tree to a canvas.
pub fn paint(node: &LayoutNode, canvas: &impl Canvas) {
    paint_node(node, canvas);
    for child in &node.children {
        paint(child, canvas);
    }
}

fn paint_node(node: &LayoutNode, canvas: &impl Canvas) {
    let r = node.rect;

    // Paint based on view kind (structural nodes)
    match node.view_kind {
        "Column" | "Row" | "Stack" | "Center" | "Pad" => {
            // No visual output for pure layout containers
        }
        "Sidebar" => {
            canvas.fill_rect(r.x, r.y, r.w, r.h, color::SURFACE_1);
            canvas.vline(r.x + r.w, r.y, r.h, color::BORDER_SUBTLE);
        }
        "Toolbar" => {
            canvas.fill_rect(r.x, r.y, r.w, r.h, color::SURFACE_2);
            canvas.hline(r.x, r.y + r.h, r.w, color::BORDER_SUBTLE);
        }
        "StatusBar" => {
            canvas.fill_rect(r.x, r.y, r.w, r.h, color::SURFACE_0);
            canvas.hline(r.x, r.y, r.w, color::BORDER_SUBTLE);
        }
        "Content" | "Window" => {
            canvas.fill_rect(r.x, r.y, r.w, r.h, color::SURFACE_0);
        }
        "Widget" => {
            // Widget leaf — delegate to widget painter
            // We re-read from the node's widget field
            // For now we use a placeholder until full widget ref passing is done
        }
        _ => {}
    }
}

/// Paint a widget directly (called from apps that still use direct NDL)
/// This bridges the old direct-draw API with the new NovUI pipeline.
pub fn paint_widget(
    canvas: &impl Canvas,
    kind: &WidgetKind,
    state: WidgetState,
    x: u32, y: u32, w: u32, h: u32,
) {
    let acc = ndl::accent();
    let ctx = match state {
        WidgetState::Pressed  => Context { accent: acc, enabled: true, focused: false, hovered: false, pressed: true },
        WidgetState::Focused  => Context { accent: acc, enabled: true, focused: true, hovered: false, pressed: false },
        WidgetState::Disabled => Context::disabled(),
        WidgetState::Hovered  => Context { accent: acc, enabled: true, focused: false, hovered: true, pressed: false },
        _                     => Context::normal(),
    };

    match kind {
        WidgetKind::Button { label, primary } => {
            paint_button(canvas, x, y, w, label, *primary, &ctx);
        }
        WidgetKind::Text { content, role, color } => {
            let col = color.unwrap_or_else(|| role.default_color());
            paint_text_scaled(canvas, x, y, content, role.to_ndl(), col);
        }
        WidgetKind::Card { title, subtitle, selected } => {
            paint_card(canvas, x, y, w, h, title, subtitle, *selected);
        }
        WidgetKind::NavItem { label, active } => {
            paint_nav_item(canvas, x, y, w, label, *active);
        }
        WidgetKind::Toggle { label, on } => {
            paint_toggle(canvas, x, y, *on, label);
        }
        WidgetKind::Input { placeholder, value } => {
            paint_input(canvas, x, y, w, placeholder, value, state == WidgetState::Focused);
        }
        WidgetKind::Progress { pct, danger_at } => {
            paint_progress(canvas, x, y, w, *pct, *danger_at);
        }
        WidgetKind::Status { label, ok } => {
            paint_status(canvas, x, y, label, *ok);
        }
        WidgetKind::Label { key, value } => {
            paint_label(canvas, x, y, key, value);
        }
        WidgetKind::SectionHeader { title } => {
            paint_section_header(canvas, x, y, w, title);
        }
        WidgetKind::Separator => {
            canvas.hline(x, y, w, color::BORDER_SUBTLE);
        }
        WidgetKind::Spacer => {}
        WidgetKind::ListView { items, selected } => {
            paint_list_view(canvas, x, y, w, h, items, selected, &ctx);
        }
        WidgetKind::GridView { items, selected } => {
            paint_grid_view(canvas, x, y, w, h, items, selected, &ctx);
        }
        WidgetKind::TreeView { items, expanded } => {
            // Simplified rendering
            paint_list_view(canvas, x, y, w, h, items, expanded, &ctx);
        }
        WidgetKind::Breadcrumb { path } => {
            canvas.draw_str(x + 4, y + 4, path, color::TEXT_PRIMARY, color::TRANSPARENT);
        }
        WidgetKind::Toolbar { actions } => {
            let mut cx = x;
            for a in actions {
                canvas.draw_str(cx + 8, y + 4, a, color::TEXT_PRIMARY, color::TRANSPARENT);
                cx += 60;
            }
        }
        WidgetKind::ContextMenu { actions } => {
            canvas.fill_rect(x, y, w, h, color::SURFACE_2);
            canvas.hline(x, y, w, color::BORDER_MID);
            canvas.hline(x, y+h-1, w, color::BORDER_MID);
            canvas.vline(x, y, h, color::BORDER_MID);
            canvas.vline(x+w-1, y, h, color::BORDER_MID);
            let mut cy = y + 4;
            for a in actions {
                canvas.draw_str(x + 8, cy, a, color::TEXT_PRIMARY, color::TRANSPARENT);
                cy += 20;
            }
        }
        WidgetKind::SplitView { left_pct } => {
            let split_x = x + (w * left_pct) / 100;
            canvas.vline(split_x, y, h, color::BORDER_SUBTLE);
        }
    }
}

// ── Advanced Widget Painters ──────────────────────────────────────────────────

fn paint_list_view(canvas: &impl Canvas, x: u32, y: u32, w: u32, h: u32, items: &[String], selected: &[String], ctx: &Context) {
    let mut cy = y;
    for item in items {
        if cy + 24 > y + h { break; }
        if selected.contains(item) {
            canvas.fill_rect(x, cy, w, 24, color::SURFACE_2);
        }
        canvas.draw_str(x + 8, cy + 4, item, color::TEXT_PRIMARY, color::TRANSPARENT);
        cy += 24;
    }
}

fn paint_grid_view(canvas: &impl Canvas, x: u32, y: u32, w: u32, h: u32, items: &[String], selected: &[String], ctx: &Context) {
    let cell_w = 64;
    let cell_h = 64;
    let mut cx = x;
    let mut cy = y;
    for item in items {
        if cx + cell_w > x + w {
            cx = x;
            cy += cell_h;
        }
        if cy + cell_h > y + h { break; }
        
        if selected.contains(item) {
            canvas.fill_rect(cx, cy, cell_w, cell_h, color::SURFACE_2);
        }
        canvas.draw_str(cx + 4, cy + 20, "📄", color::TEXT_PRIMARY, color::TRANSPARENT);
        
        // Trim name to fit
        let display_name = if item.len() > 6 { &item[..6] } else { item };
        canvas.draw_str(cx + 4, cy + 40, display_name, color::TEXT_PRIMARY, color::TRANSPARENT);
        
        cx += cell_w;
    }
}

// ── Widget Painters ───────────────────────────────────────────────────────────

fn paint_button(canvas: &impl Canvas, x: u32, y: u32, w: u32,
                label: &str, primary: bool, ctx: &Context) {
    let h = crate::ndl::component::BTN_H;
    let (bg, fg, border) = if primary {
        (ctx.accent, color::TEXT_INVERSE, ctx.accent)
    } else {
        (color::SURFACE_2, color::TEXT_PRIMARY, color::BORDER_MID)
    };
    fill_rounded(canvas, x, y, w, h, bg, border);
    let tx = x + (w.saturating_sub(label.len() as u32 * 8)) / 2;
    let ty = y + (h - 16) / 2;
    canvas.draw_str(tx, ty, label, fg, color::TRANSPARENT);
}

fn paint_card(canvas: &impl Canvas, x: u32, y: u32, w: u32, h: u32,
              title: &str, subtitle: &str, selected: bool) {
    let acc = ndl::accent();
    let bg     = if selected { color::SURFACE_2 } else { color::SURFACE_1 };
    let border = if selected { acc } else { color::BORDER_SUBTLE };
    fill_rounded(canvas, x, y, w, h, bg, border);
    if selected {
        canvas.fill_rect(x + 1, y + 2, 3, h - 4, acc);
    }
    canvas.draw_str(x + spacing::MD, y + spacing::SM, title, color::TEXT_PRIMARY, color::TRANSPARENT);
    canvas.draw_str(x + spacing::MD, y + spacing::SM + 18, subtitle, color::TEXT_SECONDARY, color::TRANSPARENT);
}

fn paint_nav_item(canvas: &impl Canvas, x: u32, y: u32, w: u32,
                  label: &str, active: bool) {
    let acc = ndl::accent();
    let h = crate::ndl::component::BTN_H + spacing::XS;
    let bg = if active { color::SURFACE_2 } else { color::TRANSPARENT };
    let bg_real = if bg == color::TRANSPARENT { color::SURFACE_1 } else { bg };
    canvas.fill_rect(x, y, w, h, bg_real);
    if active {
        canvas.fill_rect(x, y, 3, h, acc);
    }
    let fg = if active { acc } else { color::TEXT_SECONDARY };
    canvas.draw_str(x + spacing::MD + if active { 6 } else { 3 }, y + spacing::SM, label, fg, color::TRANSPARENT);
}

fn paint_toggle(canvas: &impl Canvas, x: u32, y: u32, on: bool, label: &str) {
    let acc = ndl::accent();
    let track = if on { acc } else { color::BORDER_MID };
    canvas.fill_rect(x, y, 36, 18, track);
    let thumb_x = if on { x + 20 } else { x + 2 };
    canvas.fill_rect(thumb_x, y + 2, 14, 14, color::TEXT_PRIMARY);
    canvas.draw_str(x + 44, y + 1, label, color::TEXT_PRIMARY, color::TRANSPARENT);
}

fn paint_input(canvas: &impl Canvas, x: u32, y: u32, w: u32,
               placeholder: &str, value: &str, focused: bool) {
    let acc = ndl::accent();
    let border = if focused { acc } else { color::BORDER_MID };
    let h = crate::ndl::component::INPUT_H;
    fill_rounded(canvas, x, y, w, h, color::SURFACE_2, border);
    canvas.draw_str(x + spacing::SM, y + (h - 16) / 2, ">", color::TEXT_TERTIARY, color::TRANSPARENT);
    let tx = x + spacing::SM + 10;
    let ty = y + (h - 16) / 2;
    if value.is_empty() {
        canvas.draw_str(tx, ty, placeholder, color::TEXT_TERTIARY, color::TRANSPARENT);
    } else {
        canvas.draw_str(tx, ty, value, color::TEXT_PRIMARY, color::TRANSPARENT);
        if focused {
            let cx = tx + value.len() as u32 * 8;
            canvas.vline(cx, ty, 16, acc);
        }
    }
}

fn paint_progress(canvas: &impl Canvas, x: u32, y: u32, w: u32, pct: u32, danger_at: u32) {
    let acc = ndl::accent();
    canvas.fill_rect(x, y, w, 12, color::GAUGE_TRACK);
    canvas.draw_rect(x, y, w, 12, color::BORDER_SUBTLE);
    let fill = (w * pct.min(100)) / 100;
    let col = if danger_at > 0 && pct >= danger_at { color::GAUGE_REDLINE } else { acc };
    if fill > 2 {
        canvas.fill_rect(x + 1, y + 1, fill - 2, 10, col);
    }
}

fn paint_status(canvas: &impl Canvas, x: u32, y: u32, label: &str, ok: bool) {
    let col = if ok { color::SUCCESS } else { color::DANGER };
    canvas.fill_rect(x, y + 5, 7, 7, col);
    canvas.draw_str(x + 12, y, label, if ok { color::TEXT_PRIMARY } else { color::TEXT_SECONDARY },
        color::TRANSPARENT);
}

fn paint_label(canvas: &impl Canvas, x: u32, y: u32, key: &str, value: &str) {
    canvas.draw_str(x, y, key, color::TEXT_SECONDARY, color::TRANSPARENT);
    let vx = x + key.len() as u32 * 8 + spacing::SM;
    canvas.draw_str(vx, y, value, color::TEXT_PRIMARY, color::TRANSPARENT);
}

fn paint_section_header(canvas: &impl Canvas, x: u32, y: u32, w: u32, title: &str) {
    let h = 16 + spacing::XS;
    canvas.fill_rect(x, y, w, h, color::SURFACE_2);
    canvas.hline(x, y + h, w, color::BORDER_SUBTLE);
    canvas.draw_str(x + spacing::MD, y + spacing::XS / 2, title, color::TEXT_SECONDARY, color::TRANSPARENT);
}

fn paint_text_scaled(canvas: &impl Canvas, x: u32, y: u32, text: &str,
                     role: TypeRole, col: u32) {
    let scale = role.scale();
    let char_w = 8 * scale;
    let mut cx = x;
    for c in text.bytes() {
        if cx + char_w > canvas.width() { break; }
        let glyph = crate::font::FONT[c as usize];
        for row in 0..16u32 {
            let bits = glyph[row as usize];
            for bit in 0..8u32 {
                if bits & (0x80 >> bit) != 0 {
                    for dy in 0..scale {
                        for dx in 0..scale {
                            canvas.put_pixel(cx + bit * scale + dx, y + row * scale + dy, col);
                        }
                    }
                }
            }
        }
        cx += char_w;
    }
}

// ── Helpers ───────────────────────────────────────────────────────────────────

fn fill_rounded(canvas: &impl Canvas, x: u32, y: u32, w: u32, h: u32, bg: u32, border: u32) {
    canvas.fill_rect(x, y, w, h, bg);
    if border != color::TRANSPARENT {
        canvas.draw_rect(x, y, w, h, border);
    }
    // Soften corners
    if w > 4 && h > 4 {
        canvas.put_pixel(x,     y,     bg);
        canvas.put_pixel(x + 1, y,     bg);
        canvas.put_pixel(x,     y + 1, bg);
        if x + w < u32::MAX && y + h < u32::MAX {
            canvas.put_pixel(x + w - 1, y,     bg);
            canvas.put_pixel(x + w - 2, y,     bg);
            canvas.put_pixel(x + w - 1, y + 1, bg);
            canvas.put_pixel(x,     y + h - 1, bg);
            canvas.put_pixel(x + 1, y + h - 1, bg);
            canvas.put_pixel(x + w - 1, y + h - 1, bg);
            canvas.put_pixel(x + w - 2, y + h - 1, bg);
        }
    }
}
