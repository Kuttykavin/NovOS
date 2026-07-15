//! NovOS Boot Animation — NDL Compliant
//!
//! Philosophy: Porsche startup. Not a race game.
//!
//! Sequence:
//!   1. Fade in from black — void surface
//!   2. NovOS wordmark appears — centered, elegant
//!   3. Tagline fades in below
//!   4. Single gauge sweep — precision, not spectacle
//!   5. Progress bar fills smoothly
//!   6. Status messages appear — through NCL
//!   7. "READY" state — smooth transition to desktop
//!
//! Every timing value comes from NDL timing constants.
//! Every color comes from NDL color palette.

use crate::framebuffer::FB;
use crate::ndl::{self, color, spacing, type_scale, component};
use crate::speaker;

pub fn run() {
    let (w, h) = { let fb = FB.lock(); (fb.width, fb.height) };
    let cx = w / 2;
    let cy = h / 2;

    // 1. Start with void
    { let fb = FB.lock(); fb.clear(color::VOID); }

    // 2. Play startup tone — subtle, not loud
    speaker::play_tone(440, 80);
    speaker::wait(80);
    speaker::play_tone(550, 60);
    speaker::wait(60);

    // 3. Draw wordmark — fade in via step rendering
    draw_wordmark(w, cx);
    speaker::wait(200);

    // 4. Draw tagline
    draw_tagline(w, cy, h);
    speaker::wait(150);

    // 5. Gauge sweep — single, centered, elegant
    draw_gauge_boot(cx, cy, w, h);

    // 6. Final ready state
    draw_ready(w, h);
    speaker::wait(400);

    // 7. Clear to desktop background
    { let fb = FB.lock(); ndl::draw_desktop_bg(&fb); }
}

// ── Wordmark ─────────────────────────────────────────────────────────────────

fn draw_wordmark(w: u32, cx: u32) {
    let fb = FB.lock();
    let acc = ndl::accent();

    // "NOVOS" — 3× scale, centered
    let title = "NOVOS";
    let title_w = title.len() as u32 * type_scale::TITLE_W;
    let tx = cx.saturating_sub(title_w / 2);
    let ty = 80u32;

    ndl::draw_text_3x(&fb, tx, ty, title, acc);

    // Thin accent underline — precision detail
    let line_w = title_w + spacing::XL;
    let lx = cx.saturating_sub(line_w / 2);
    fb.hline(lx, ty + type_scale::TITLE_H + spacing::SM, line_w, acc);

    // Version — subtle, right-aligned with title
    let ver = "v0.3";
    let vx = tx + title_w + spacing::MD;
    fb.draw_str(vx, ty + type_scale::TITLE_H - type_scale::BODY_H, ver, color::TEXT_TERTIARY, color::TRANSPARENT);
}

// ── Tagline ───────────────────────────────────────────────────────────────────

fn draw_tagline(w: u32, cy: u32, h: u32) {
    let fb = FB.lock();
    let tag = crate::ncl::translate("Premium computing. Automotive soul.");
    let tag_w = tag.len() as u32 * type_scale::BODY_W;
    let tx = (w / 2).saturating_sub(tag_w / 2);
    // Place tagline between wordmark and gauge
    let ty = 80 + type_scale::TITLE_H + spacing::XL;
    fb.draw_str(tx, ty, &tag, color::TEXT_SECONDARY, color::TRANSPARENT);
}

// ── Boot Gauge — the ONE automotive element ───────────────────────────────────
//
// This is the signature NovOS moment.
// A single, elegant tachometer sweep.
// Precision. Not spectacle.

fn draw_gauge_boot(cx: u32, cy: u32, w: u32, h: u32) {
    let fb_dims = { let fb = FB.lock(); (fb.width, fb.height) };
    let r = component::GAUGE_LG_R;

    // Gauge center — slightly below vertical midpoint
    let gx = cx;
    let gy = 80 + type_scale::TITLE_H + spacing::XL * 3 + r;

    // Draw static gauge face
    draw_gauge_face(gx, gy, r);

    // Boot status messages — go through NCL
    let steps = [
        (0u32,  "Initializing kernel..."),
        (20,    "Loading memory..."),
        (40,    "Mounting filesystem..."),
        (60,    "Starting network..."),
        (80,    "Starting NOV assistant..."),
        (100,   "Systems nominal."),
    ];

    let mut prev_rpm = 0u32;

    for (pct, status_key) in &steps {
        let target_rpm = pct * 80; // 0–8000 RPM

        // Sweep needle smoothly to target
        while prev_rpm < target_rpm {
            draw_needle(gx, gy, r, prev_rpm, false);
            speaker::wait(8);
            draw_needle(gx, gy, r, prev_rpm, true);
            prev_rpm += 120;
        }

        // Update progress bar and status
        draw_progress(w, gy + r + spacing::LG * 2, w - spacing::XL * 4, *pct);
        draw_status_msg(w, gy + r + spacing::LG * 2 + 22, status_key);

        speaker::wait(80);
    }

    // Hold at max, brief pause
    draw_needle(gx, gy, r, 8000, false);
    speaker::play_tone(880, 60);
    speaker::wait(200);

    // Drop to idle — smooth, satisfying
    let mut rpm = 8000u32;
    while rpm > 1800 {
        draw_needle(gx, gy, r, rpm, false);
        speaker::wait(6);
        draw_needle(gx, gy, r, rpm, true);
        rpm = rpm.saturating_sub(100);
    }
    draw_needle(gx, gy, r, 1800, false);
}

fn draw_gauge_face(cx: u32, cy: u32, r: u32) {
    let fb = FB.lock();
    let acc = ndl::accent();

    // Outer ring — thin, precision border
    draw_circle_fb(&fb, cx as i32, cy as i32, r as i32 + 2, color::BORDER_MID);
    draw_circle_fb(&fb, cx as i32, cy as i32, r as i32,     color::BORDER_STRONG);

    // Gauge background fill
    // (just the inner area — we draw arcs for the ticks)

    // Tick marks — 9 major (0–8k), minor between
    let labels = ["0","1","2","3","4","5","6","7","8"];
    for i in 0..=8usize {
        let angle = 225i32 - (i as i32 * 270 / 8);
        let is_red = i >= 7;
        let tick_col = if is_red { color::GAUGE_REDLINE } else { color::GAUGE_TICK };

        // Major tick
        let tick_len = r as i32 / 6;
        let (x1, y1) = polar(cx, cy, r as i32 - tick_len, angle);
        let (x2, y2) = polar(cx, cy, r as i32 - 1, angle);
        draw_line_fb(&fb, x1, y1, x2, y2, tick_col);

        // Label — NDL gauge label color, centered on angle
        let lr = r as i32 - tick_len - 14;
        let (lx, ly) = polar(cx, cy, lr, angle);
        let label = labels[i];
        let lx_centered = (lx - label.len() as i32 * 4).max(0) as u32;
        let ly_centered = (ly - 8).max(0) as u32;
        if lx_centered < 2000 && ly_centered < 2000 {
            fb.draw_str(lx_centered, ly_centered, label,
                if is_red { color::GAUGE_REDLINE } else { color::GAUGE_LABEL },
                color::TRANSPARENT);
        }

        // 4 minor ticks between each major
        if i < 8 {
            let next_angle = 225i32 - ((i as i32 + 1) * 270 / 8);
            let step = (next_angle - angle) / 5;
            for j in 1..5 {
                let ma = angle - j * step;
                let mt = r as i32 / 14;
                let (mx1, my1) = polar(cx, cy, r as i32 - mt, ma);
                let (mx2, my2) = polar(cx, cy, r as i32 - 1, ma);
                draw_line_fb(&fb, mx1, my1, mx2, my2, color::SURFACE_2);
            }
        }
    }

    // Center label — through NCL
    let rpm_label = crate::ncl::dash_labels().rpm;
    let lw = rpm_label.len() as u32 * type_scale::BODY_W;
    fb.draw_str(cx.saturating_sub(lw / 2), cy - 10, rpm_label, color::TEXT_TERTIARY, color::TRANSPARENT);

    // Center pivot dot
    let pa = acc;
    for dr in 0..5u32 {
        draw_circle_fb(&fb, cx as i32, cy as i32, dr as i32, pa);
    }
}

fn draw_needle(cx: u32, cy: u32, r: u32, rpm: u32, erase: bool) {
    let fb = FB.lock();
    let acc = ndl::accent();
    let col = if erase {
        color::VOID
    } else if rpm >= 7500 {
        color::GAUGE_REDLINE
    } else {
        acc
    };

    let angle = 225i32 - (rpm as i32 * 270 / 8000);
    let nl = (r - r / 10) as i32;
    let (nx, ny) = polar(cx, cy, nl, angle);

    // Needle — 3px wide for visibility
    draw_line_fb(&fb, cx as i32, cy as i32, nx, ny, col);
    draw_line_fb(&fb, cx as i32 + 1, cy as i32, nx + 1, ny, col);
    draw_line_fb(&fb, cx as i32, cy as i32 + 1, nx, ny + 1, col);

    // Redraw center pivot (needle erasing clears it)
    if !erase {
        let pc = acc;
        for dr in 0..5u32 {
            draw_circle_fb(&fb, cx as i32, cy as i32, dr as i32, pc);
        }
    }
}

fn draw_progress(w: u32, y: u32, bar_w: u32, pct: u32) {
    let fb = FB.lock();
    let bx = (w - bar_w) / 2;

    // Track
    fb.fill_rect(bx, y, bar_w, 4, color::GAUGE_TRACK);
    fb.draw_rect(bx, y, bar_w, 4, color::BORDER_SUBTLE);

    // Fill — smooth, accent color
    let fill = (bar_w * pct.min(100)) / 100;
    if fill > 0 {
        fb.fill_rect(bx, y, fill, 4, ndl::accent());
    }
}

fn draw_status_msg(w: u32, y: u32, key: &str) {
    let fb = FB.lock();
    // Clear previous line
    fb.fill_rect(0, y, w, type_scale::BODY_H, color::VOID);
    // Translate through NCL
    let msg = crate::ncl::translate(key);
    let mw = msg.len() as u32 * type_scale::BODY_W;
    let mx = (w / 2).saturating_sub(mw / 2);
    fb.draw_str(mx, y, &msg, color::TEXT_TERTIARY, color::TRANSPARENT);
}

// ── Ready screen ──────────────────────────────────────────────────────────────

fn draw_ready(w: u32, h: u32) {
    let fb = FB.lock();
    let acc = ndl::accent();

    // "READY" — 2× scale, centered
    let ready = "READY";
    let rw = ready.len() as u32 * type_scale::SUBTITLE_W;
    let rx = (w / 2).saturating_sub(rw / 2);
    let ry = h - 100;

    ndl::draw_text_2x(&fb, rx, ry, ready, acc);

    // Sub-message through NCL
    let sub = crate::ncl::translate("All systems operational.");
    let sw = sub.len() as u32 * type_scale::BODY_W;
    let sx = (w / 2).saturating_sub(sw / 2);
    fb.draw_str(sx, ry + type_scale::SUBTITLE_H + spacing::SM, &sub, color::TEXT_TERTIARY, color::TRANSPARENT);

    // Final soft beep — confirmation sound
    speaker::play_tone(660, 40);
    speaker::wait(40);
    speaker::play_tone(880, 60);
}

// ── Drawing primitives (boot animation scoped) ────────────────────────────────

fn polar(cx: u32, cy: u32, r: i32, deg: i32) -> (i32, i32) {
    let d = (((deg % 360) + 360) % 360) as usize;
    let x = cx as i32 + r * COS[d] / 1000;
    let y = cy as i32 - r * SIN[d] / 1000;
    (x, y)
}

fn draw_circle_fb(fb: &crate::framebuffer::Framebuffer, cx: i32, cy: i32, r: i32, col: u32) {
    let mut x = r; let mut y = 0i32; let mut e = 0i32;
    while x >= y {
        for (px, py) in [
            (cx+x, cy+y),(cx+y, cy+x),(cx-y, cy+x),(cx-x, cy+y),
            (cx-x, cy-y),(cx-y, cy-x),(cx+y, cy-x),(cx+x, cy-y),
        ] {
            if px>=0 && py>=0 && (px as u32)<fb.width && (py as u32)<fb.height {
                fb.put_pixel(px as u32, py as u32, col);
            }
        }
        y+=1; e+=1+2*y;
        if 2*(e-x)+1>0 { x-=1; e+=1-2*x; }
    }
}

fn draw_line_fb(fb: &crate::framebuffer::Framebuffer, x0: i32, y0: i32, x1: i32, y1: i32, col: u32) {
    let (dx,dy)=((x1-x0).abs(),(y1-y0).abs());
    let (sx,sy)=(if x0<x1{1}else{-1},if y0<y1{1}else{-1});
    let mut e=dx-dy; let mut x=x0; let mut y=y0;
    loop {
        if x>=0&&y>=0&&(x as u32)<fb.width&&(y as u32)<fb.height {
            fb.put_pixel(x as u32, y as u32, col);
        }
        if x==x1&&y==y1{break;}
        let e2=2*e;
        if e2>-dy{e-=dy;x+=sx;}
        if e2<dx{e+=dx;y+=sy;}
    }
}

// Trig tables ×1000
static COS: [i32; 360] = [
    1000,999,999,998,997,996,994,992,990,987,984,981,978,974,970,965,961,956,951,945,
    939,933,927,920,913,906,898,891,882,874,866,857,848,838,829,819,809,798,788,777,
    766,754,743,731,719,707,694,682,669,656,642,629,615,601,587,573,559,544,529,515,
    500,484,469,453,438,422,406,390,374,358,342,325,309,292,275,258,241,224,207,190,
    173,156,139,121,104,87,70,52,35,17,0,-17,-35,-52,-70,-87,-104,-121,-139,-156,
    -173,-190,-207,-224,-241,-258,-275,-292,-309,-325,-342,-358,-374,-390,-406,-422,-438,-453,-469,-484,
    -500,-515,-529,-544,-559,-573,-587,-601,-615,-629,-642,-656,-669,-682,-694,-707,-719,-731,-743,-754,
    -766,-777,-788,-798,-809,-819,-829,-838,-848,-857,-866,-874,-882,-891,-898,-906,-913,-920,-927,-933,
    -939,-945,-951,-956,-961,-965,-970,-974,-978,-981,-984,-987,-990,-992,-994,-996,-997,-998,-999,-999,
    -1000,-999,-999,-998,-997,-996,-994,-992,-990,-987,-984,-981,-978,-974,-970,-965,-961,-956,-951,-945,
    -939,-933,-927,-920,-913,-906,-898,-891,-882,-874,-866,-857,-848,-838,-829,-819,-809,-798,-788,-777,
    -766,-754,-743,-731,-719,-707,-694,-682,-669,-656,-642,-629,-615,-601,-587,-573,-559,-544,-529,-515,
    -500,-484,-469,-453,-438,-422,-406,-390,-374,-358,-342,-325,-309,-292,-275,-258,-241,-224,-207,-190,
    -173,-156,-139,-121,-104,-87,-70,-52,-35,-17,0,17,35,52,70,87,104,121,139,156,
    173,190,207,224,241,258,275,292,309,325,342,358,374,390,406,422,438,453,469,484,
    500,515,529,544,559,573,587,601,615,629,642,656,669,682,694,707,719,731,743,754,
    766,777,788,798,809,819,829,838,848,857,866,874,882,891,898,906,913,920,927,933,
    939,945,951,956,961,965,970,974,978,981,984,987,990,992,994,996,997,998,999,999,
];
static SIN: [i32; 360] = [
    0,17,35,52,70,87,104,121,139,156,173,190,207,224,241,258,275,292,309,325,
    342,358,374,390,406,422,438,453,469,484,500,515,529,544,559,573,587,601,615,629,
    642,656,669,682,694,707,719,731,743,754,766,777,788,798,809,819,829,838,848,857,
    866,874,882,891,898,906,913,920,927,933,939,945,951,956,961,965,970,974,978,981,
    984,987,990,992,994,996,997,998,999,999,1000,999,999,998,997,996,994,992,990,987,
    984,981,978,974,970,965,961,956,951,945,939,933,927,920,913,906,898,891,882,874,
    866,857,848,838,829,819,809,798,788,777,766,754,743,731,719,707,694,682,669,656,
    642,629,615,601,587,573,559,544,529,515,500,484,469,453,438,422,406,390,374,358,
    342,325,309,292,275,258,241,224,207,190,173,156,139,121,104,87,70,52,35,17,
    0,-17,-35,-52,-70,-87,-104,-121,-139,-156,-173,-190,-207,-224,-241,-258,-275,-292,-309,-325,
    -342,-358,-374,-390,-406,-422,-438,-453,-469,-484,-500,-515,-529,-544,-559,-573,-587,-601,-615,-629,
    -642,-656,-669,-682,-694,-707,-719,-731,-743,-754,-766,-777,-788,-798,-809,-819,-829,-838,-848,-857,
    -866,-874,-882,-891,-898,-906,-913,-920,-927,-933,-939,-945,-951,-956,-961,-965,-970,-974,-978,-981,
    -984,-987,-990,-992,-994,-996,-997,-998,-999,-999,-1000,-999,-999,-998,-997,-996,-994,-992,-990,-987,
    -984,-981,-978,-974,-970,-965,-961,-956,-951,-945,-939,-933,-927,-920,-913,-906,-898,-891,-882,-874,
    -866,-857,-848,-838,-829,-819,-809,-798,-788,-777,-766,-754,-743,-731,-719,-707,-694,-682,-669,-656,
    -642,-629,-615,-601,-587,-573,-559,-544,-529,-515,-500,-484,-469,-453,-438,-422,-406,-390,-374,-358,
    -342,-325,-309,-292,-275,-258,-241,-224,-207,-190,-173,-156,-139,-121,-104,-87,-70,-52,-35,-17,
];
