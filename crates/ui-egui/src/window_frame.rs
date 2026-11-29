//! The window frame drawn by the app itself: one coloured bar that is both the title bar and the
//! app's own title row, with Windows-style minimize / maximize / close buttons at its right edge
//! and invisible resize zones around the window.
//!
//! Windows and Linux draw it by default. macOS keeps its own traffic lights. Set
//! `<APP>_TITLEBAR=system` to get the desktop's title bar back (and `=app` to force this one).

use egui::viewport::ResizeDirection;
use egui::{Align2, Color32, CursorIcon, Pos2, Rect, Sense, Stroke, Vec2};
use std::sync::atomic::{AtomicBool, Ordering};

/// How wide a caption button is, as in Windows.
pub const CAPTION_WIDTH: f32 = 46.0;
const BUTTONS: f32 = 3.0;
/// How far into the window an edge resizes it, and how far along an edge a corner reaches.
const EDGE: f32 = 5.0;
const CORNER: f32 = 16.0;

static APP_DRAWN: AtomicBool = AtomicBool::new(false);

/// Whether the app draws the frame, from the platform and the `<var>` override. The default is yes
/// everywhere but macOS and the web.
pub fn decide(var: &str) -> bool {
    match std::env::var(var).ok().as_deref().map(str::trim) {
        Some("app") => true,
        Some("system" | "desktop") => false,
        _ => cfg!(any(target_os = "windows", target_os = "linux", target_os = "freebsd", target_os = "openbsd", target_os = "netbsd")),
    }
}

/// Records the decision for the whole process; call before the window is created.
pub fn set_app_drawn(drawn: bool) {
    APP_DRAWN.store(drawn, Ordering::Relaxed);
}

/// Whether this process draws its own window frame.
pub fn app_drawn() -> bool {
    APP_DRAWN.load(Ordering::Relaxed)
}

/// The width the caption buttons take at the right of the bar: nothing when the desktop draws them.
pub fn reserved_width() -> f32 {
    if app_drawn() { BUTTONS * CAPTION_WIDTH } else { 0.0 }
}

#[derive(Clone, Copy, PartialEq)]
enum Button {
    Minimize,
    Maximize,
    Close,
}

/// Draws the caption buttons over the top right corner, backed by the bar colour, and the resize
/// zones and hairline border around the window. `height` is the bar's height. Call once per frame
/// after the rest of the window, so it sits on top.
pub fn show(ctx: &egui::Context, bar: Color32, height: f32) {
    if !app_drawn() {
        return;
    }
    let (maximized, fullscreen) = ctx.input(|i| (i.viewport().maximized.unwrap_or(false), i.viewport().fullscreen.unwrap_or(false)));
    if fullscreen {
        return;
    }
    let screen = ctx.content_rect();
    let width = BUTTONS * CAPTION_WIDTH;
    egui::Area::new(egui::Id::new("flow_caption_buttons"))
        .order(egui::Order::Foreground)
        .fixed_pos(Pos2::new(screen.right() - width, screen.top()))
        .interactable(true)
        .show(ctx, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            let strip = Rect::from_min_size(ui.max_rect().min, Vec2::new(width, height));
            ui.painter().rect_filled(strip, 0.0, bar);
            for (n, button) in [Button::Minimize, Button::Maximize, Button::Close].into_iter().enumerate() {
                let rect = Rect::from_min_size(strip.min + Vec2::new(n as f32 * CAPTION_WIDTH, 0.0), Vec2::new(CAPTION_WIDTH, height));
                let label = match button {
                    Button::Minimize => "Minimize",
                    Button::Maximize if maximized => "Restore",
                    Button::Maximize => "Maximize",
                    Button::Close => "Close",
                };
                let response = ui.interact(rect, ui.id().with(("caption", n)), Sense::click());
                response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, label));
                paint(ui.painter(), rect, button, maximized, &response);
                if response.clicked() {
                    match button {
                        Button::Minimize => ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true)),
                        Button::Maximize => ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized)),
                        Button::Close => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    }
                }
            }
        });
    if maximized {
        return;
    }
    egui::Area::new(egui::Id::new("flow_resize_edges"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .pivot(Align2::LEFT_TOP)
        .interactable(true)
        .show(ctx, |ui| {
            ui.set_min_size(Vec2::ZERO);
            for (n, (direction, rect)) in zones(screen).into_iter().enumerate() {
                if rect.width() <= 0.0 || rect.height() <= 0.0 {
                    continue;
                }
                let response = ui.interact(rect, ui.id().with(("edge", n)), Sense::drag()).on_hover_cursor(cursor(direction));
                if response.drag_started() {
                    ctx.send_viewport_cmd(egui::ViewportCommand::BeginResize(direction));
                }
            }
            // Without the desktop's frame or shadow a hairline keeps the window apart from what is behind it.
            ui.painter().rect_stroke(screen, 0.0, Stroke::new(1.0, Color32::from_black_alpha(90)), egui::StrokeKind::Inside);
        });
}

/// Windows' look: a flat wash on hover, red under Close, 10-point glyphs of hairlines in white.
fn paint(painter: &egui::Painter, rect: Rect, button: Button, maximized: bool, response: &egui::Response) {
    let down = response.is_pointer_button_down_on();
    let over = response.hovered() || down;
    if over && button == Button::Close {
        painter.rect_filled(rect, 0.0, if down { Color32::from_rgb(241, 112, 122) } else { Color32::from_rgb(232, 17, 35) });
    } else if over {
        painter.rect_filled(rect, 0.0, Color32::from_white_alpha(if down { 60 } else { 36 }));
    }
    let stroke = Stroke::new(1.0, Color32::WHITE);
    let c = rect.center();
    let at = |x: f32, y: f32| Pos2::new((c.x - 5.0 + x).round() + 0.5, (c.y - 5.0 + y).round() + 0.5);
    match button {
        Button::Minimize => {
            painter.line_segment([at(0.0, 5.0), at(10.0, 5.0)], stroke);
        }
        Button::Maximize if maximized => {
            painter.rect_stroke(Rect::from_two_pos(at(0.0, 2.0), at(8.0, 10.0)), 0.0, stroke, egui::StrokeKind::Middle);
            painter.line_segment([at(2.0, 2.0), at(2.0, 0.0)], stroke);
            painter.line_segment([at(2.0, 0.0), at(10.0, 0.0)], stroke);
            painter.line_segment([at(10.0, 0.0), at(10.0, 8.0)], stroke);
            painter.line_segment([at(10.0, 8.0), at(8.0, 8.0)], stroke);
        }
        Button::Maximize => {
            painter.rect_stroke(Rect::from_two_pos(at(0.0, 0.0), at(10.0, 10.0)), 0.0, stroke, egui::StrokeKind::Middle);
        }
        Button::Close => {
            painter.line_segment([at(0.0, 0.0), at(10.0, 10.0)], stroke);
            painter.line_segment([at(10.0, 0.0), at(0.0, 10.0)], stroke);
        }
    }
}

/// The resize zones of a window filling `rect`: edges, and corners as two strips.
fn zones(rect: Rect) -> Vec<(ResizeDirection, Rect)> {
    let (l, r, t, b) = (rect.left(), rect.right(), rect.top(), rect.bottom());
    let zone = |x0: f32, x1: f32, y0: f32, y1: f32| Rect::from_min_max(Pos2::new(x0, y0), Pos2::new(x1.max(x0), y1.max(y0)));
    vec![
        (ResizeDirection::NorthWest, zone(l, l + CORNER, t, t + EDGE)),
        (ResizeDirection::NorthWest, zone(l, l + EDGE, t + EDGE, t + CORNER)),
        (ResizeDirection::NorthEast, zone(r - CORNER, r, t, t + EDGE)),
        (ResizeDirection::NorthEast, zone(r - EDGE, r, t + EDGE, t + CORNER)),
        (ResizeDirection::SouthWest, zone(l, l + CORNER, b - EDGE, b)),
        (ResizeDirection::SouthWest, zone(l, l + EDGE, b - CORNER, b - EDGE)),
        (ResizeDirection::SouthEast, zone(r - CORNER, r, b - EDGE, b)),
        (ResizeDirection::SouthEast, zone(r - EDGE, r, b - CORNER, b - EDGE)),
        (ResizeDirection::North, zone(l + CORNER, r - CORNER, t, t + EDGE)),
        (ResizeDirection::South, zone(l + CORNER, r - CORNER, b - EDGE, b)),
        (ResizeDirection::West, zone(l, l + EDGE, t + CORNER, b - CORNER)),
        (ResizeDirection::East, zone(r - EDGE, r, t + CORNER, b - CORNER)),
    ]
}

fn cursor(direction: ResizeDirection) -> CursorIcon {
    match direction {
        ResizeDirection::North => CursorIcon::ResizeNorth,
        ResizeDirection::South => CursorIcon::ResizeSouth,
        ResizeDirection::East => CursorIcon::ResizeEast,
        ResizeDirection::West => CursorIcon::ResizeWest,
        ResizeDirection::NorthEast => CursorIcon::ResizeNorthEast,
        ResizeDirection::SouthEast => CursorIcon::ResizeSouthEast,
        ResizeDirection::NorthWest => CursorIcon::ResizeNorthWest,
        ResizeDirection::SouthWest => CursorIcon::ResizeSouthWest,
    }
}
