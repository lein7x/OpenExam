//! Hand-drawn 1.6pt line icons (24×24 grid), so the app does not depend on an
//! emoji font or an SVG asset pipeline.

use gpui::prelude::*;
use gpui::{Hsla, PathBuilder, Pixels, canvas, point, px};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Icon {
    Home,
    FileText,
    List,
    Layers,
    Book,
    Gear,
    Search,
    Plus,
    ChevronDown,
    ArrowLeft,
    Check,
    Close,
    Cart,
    Folder,
    Info,
    Trash,
    Sparkle,
    Clock,
}

pub fn icon(kind: Icon, size: f32, color: Hsla) -> impl IntoElement + 'static {
    canvas(
        move |bounds, _window, _cx| bounds.origin,
        move |bounds, origin, window, _cx| {
            let scale: f32 = Into::<f32>::into(bounds.size.width) / 24.0;
            let x = |v: f32| origin.x + px(v * scale);
            let y = |v: f32| origin.y + px(v * scale);
            let p = |vx: f32, vy: f32| point(x(vx), y(vy));
            let mut stroke = PathBuilder::stroke(px((1.55 * scale).max(1.0_f32)));
            let mut fill = PathBuilder::fill();
            let ring = |builder: &mut PathBuilder, cx: f32, cy: f32, r: f32| {
                builder.move_to(p(cx, cy - r));
                builder.arc_to(
                    point(px(r * scale), px(r * scale)),
                    px(0.0),
                    false,
                    true,
                    p(cx + r, cy),
                );
                builder.arc_to(
                    point(px(r * scale), px(r * scale)),
                    px(0.0),
                    false,
                    true,
                    p(cx, cy + r),
                );
                builder.arc_to(
                    point(px(r * scale), px(r * scale)),
                    px(0.0),
                    false,
                    true,
                    p(cx - r, cy),
                );
                builder.arc_to(
                    point(px(r * scale), px(r * scale)),
                    px(0.0),
                    false,
                    true,
                    p(cx, cy - r),
                );
            };

            match kind {
                Icon::Home => {
                    stroke.move_to(p(3.0, 11.0));
                    stroke.line_to(p(12.0, 3.4));
                    stroke.line_to(p(21.0, 11.0));
                    stroke.move_to(p(5.6, 9.4));
                    stroke.line_to(p(5.6, 20.4));
                    stroke.line_to(p(18.4, 20.4));
                    stroke.line_to(p(18.4, 9.4));
                    stroke.move_to(p(9.4, 20.4));
                    stroke.line_to(p(9.4, 14.2));
                    stroke.line_to(p(14.6, 14.2));
                    stroke.line_to(p(14.6, 20.4));
                }
                Icon::FileText => {
                    stroke.move_to(p(5.4, 2.8));
                    stroke.line_to(p(14.0, 2.8));
                    stroke.line_to(p(19.0, 7.8));
                    stroke.line_to(p(19.0, 21.2));
                    stroke.line_to(p(5.4, 21.2));
                    stroke.line_to(p(5.4, 2.8));
                    stroke.move_to(p(14.0, 2.8));
                    stroke.line_to(p(14.0, 7.8));
                    stroke.line_to(p(19.0, 7.8));
                    stroke.move_to(p(8.4, 12.0));
                    stroke.line_to(p(16.0, 12.0));
                    stroke.move_to(p(8.4, 16.0));
                    stroke.line_to(p(13.4, 16.0));
                }
                Icon::List => {
                    stroke.move_to(p(9.0, 6.0));
                    stroke.line_to(p(20.0, 6.0));
                    stroke.move_to(p(9.0, 12.0));
                    stroke.line_to(p(20.0, 12.0));
                    stroke.move_to(p(9.0, 18.0));
                    stroke.line_to(p(15.0, 18.0));
                    fill.move_to(p(5.4, 6.9));
                    fill.line_to(p(5.8, 7.3));
                    fill.line_to(p(4.6, 8.3));
                    fill.line_to(p(3.6, 7.3));
                    fill.close();
                    fill.move_to(p(5.4, 12.9));
                    fill.line_to(p(5.8, 13.3));
                    fill.line_to(p(4.6, 14.3));
                    fill.line_to(p(3.6, 13.3));
                    fill.close();
                }
                Icon::Layers => {
                    stroke.move_to(p(12.0, 3.2));
                    stroke.line_to(p(21.0, 8.0));
                    stroke.line_to(p(12.0, 12.8));
                    stroke.line_to(p(3.0, 8.0));
                    stroke.line_to(p(12.0, 3.2));
                    stroke.move_to(p(3.0, 13.2));
                    stroke.line_to(p(12.0, 18.0));
                    stroke.line_to(p(21.0, 13.2));
                }
                Icon::Book => {
                    stroke.move_to(p(12.0, 6.4));
                    stroke.line_to(p(12.0, 20.6));
                    stroke.move_to(p(12.0, 6.4));
                    stroke.curve_to(p(8.4, 4.6), p(10.6, 4.9));
                    stroke.line_to(p(3.4, 4.6));
                    stroke.line_to(p(3.4, 19.4));
                    stroke.line_to(p(8.2, 19.6));
                    stroke.curve_to(p(12.0, 20.6), p(10.4, 19.8));
                    stroke.move_to(p(12.0, 6.4));
                    stroke.curve_to(p(15.6, 4.6), p(13.4, 4.9));
                    stroke.line_to(p(20.6, 4.6));
                    stroke.line_to(p(20.6, 19.4));
                    stroke.line_to(p(15.8, 19.6));
                    stroke.curve_to(p(12.0, 20.6), p(13.6, 19.8));
                }
                Icon::Gear => {
                    stroke.move_to(p(12.0, 3.0));
                    stroke.line_to(p(13.4, 3.3));
                    stroke.line_to(p(14.0, 5.4));
                    stroke.line_to(p(16.2, 6.6));
                    stroke.line_to(p(18.3, 6.1));
                    stroke.line_to(p(19.7, 8.4));
                    stroke.line_to(p(18.3, 10.0));
                    stroke.line_to(p(18.3, 13.9));
                    stroke.line_to(p(19.7, 15.5));
                    stroke.line_to(p(18.3, 17.8));
                    stroke.line_to(p(16.2, 17.3));
                    stroke.line_to(p(14.0, 18.5));
                    stroke.line_to(p(13.4, 20.6));
                    stroke.line_to(p(10.6, 20.6));
                    stroke.line_to(p(10.0, 18.5));
                    stroke.line_to(p(7.8, 17.3));
                    stroke.line_to(p(5.7, 17.8));
                    stroke.line_to(p(4.3, 15.5));
                    stroke.line_to(p(5.7, 13.9));
                    stroke.line_to(p(5.7, 10.0));
                    stroke.line_to(p(4.3, 8.4));
                    stroke.line_to(p(5.7, 6.1));
                    stroke.line_to(p(7.8, 6.6));
                    stroke.line_to(p(10.0, 5.4));
                    stroke.line_to(p(10.6, 3.3));
                    stroke.line_to(p(12.0, 3.0));
                    ring(&mut stroke, 12.0, 12.0, 3.4);
                }
                Icon::Search => {
                    ring(&mut stroke, 10.4, 10.4, 6.0);
                    stroke.move_to(p(15.0, 15.0));
                    stroke.line_to(p(20.6, 20.6));
                }
                Icon::Plus => {
                    stroke.move_to(p(12.0, 4.6));
                    stroke.line_to(p(12.0, 19.4));
                    stroke.move_to(p(4.6, 12.0));
                    stroke.line_to(p(19.4, 12.0));
                }
                Icon::ChevronDown => {
                    stroke.move_to(p(6.0, 9.0));
                    stroke.line_to(p(12.0, 15.0));
                    stroke.line_to(p(18.0, 9.0));
                }
                Icon::ArrowLeft => {
                    stroke.move_to(p(20.0, 12.0));
                    stroke.line_to(p(4.0, 12.0));
                    stroke.move_to(p(10.0, 6.0));
                    stroke.line_to(p(4.0, 12.0));
                    stroke.line_to(p(10.0, 18.0));
                }
                Icon::Check => {
                    stroke.move_to(p(4.4, 12.2));
                    stroke.line_to(p(9.6, 17.4));
                    stroke.line_to(p(19.6, 6.8));
                }
                Icon::Close => {
                    stroke.move_to(p(6.0, 6.0));
                    stroke.line_to(p(18.0, 18.0));
                    stroke.move_to(p(18.0, 6.0));
                    stroke.line_to(p(6.0, 18.0));
                }
                Icon::Cart => {
                    stroke.move_to(p(2.8, 4.0));
                    stroke.line_to(p(5.4, 4.0));
                    stroke.line_to(p(8.2, 15.0));
                    stroke.line_to(p(18.6, 15.0));
                    stroke.line_to(p(20.6, 7.4));
                    stroke.line_to(p(6.4, 7.4));
                    ring(&mut stroke, 10.4, 19.6, 1.3);
                    ring(&mut stroke, 18.0, 19.6, 1.3);
                }
                Icon::Folder => {
                    stroke.move_to(p(3.0, 6.6));
                    stroke.line_to(p(9.2, 6.6));
                    stroke.line_to(p(11.0, 9.0));
                    stroke.line_to(p(21.0, 9.0));
                    stroke.line_to(p(21.0, 19.4));
                    stroke.line_to(p(3.0, 19.4));
                    stroke.line_to(p(3.0, 6.6));
                }
                Icon::Info => {
                    ring(&mut stroke, 12.0, 12.0, 8.4);
                    stroke.move_to(p(12.0, 11.0));
                    stroke.line_to(p(12.0, 16.0));
                    fill.move_to(p(12.4, 8.4));
                    fill.line_to(p(11.9, 8.9));
                    fill.line_to(p(11.4, 8.4));
                    fill.line_to(p(11.9, 7.9));
                    fill.close();
                }
                Icon::Trash => {
                    stroke.move_to(p(4.4, 6.6));
                    stroke.line_to(p(19.6, 6.6));
                    stroke.move_to(p(9.0, 3.4));
                    stroke.line_to(p(15.0, 3.4));
                    stroke.move_to(p(6.4, 6.6));
                    stroke.line_to(p(7.4, 20.6));
                    stroke.line_to(p(16.6, 20.6));
                    stroke.line_to(p(17.6, 6.6));
                    stroke.move_to(p(10.4, 10.2));
                    stroke.line_to(p(10.8, 17.0));
                    stroke.move_to(p(13.6, 10.2));
                    stroke.line_to(p(13.2, 17.0));
                }
                Icon::Sparkle => {
                    stroke.move_to(p(12.0, 3.0));
                    stroke.line_to(p(13.9, 10.1));
                    stroke.line_to(p(21.0, 12.0));
                    stroke.line_to(p(13.9, 13.9));
                    stroke.line_to(p(12.0, 21.0));
                    stroke.line_to(p(10.1, 13.9));
                    stroke.line_to(p(3.0, 12.0));
                    stroke.line_to(p(10.1, 10.1));
                    stroke.line_to(p(12.0, 3.0));
                }
                Icon::Clock => {
                    ring(&mut stroke, 12.0, 12.0, 8.4);
                    stroke.move_to(p(12.0, 7.4));
                    stroke.line_to(p(12.0, 12.3));
                    stroke.line_to(p(15.6, 14.2));
                }
            }

            if let Ok(path) = stroke.build() {
                window.paint_path(path, color);
            }
            if kind == Icon::List || kind == Icon::Info {
                if let Ok(path) = fill.build() {
                    window.paint_path(path, color);
                }
            }
        },
    )
    .w(px(size))
    .h(px(size))
    .flex_shrink_0()
}

/// Small colored dot used for subject legends.
pub fn dot(color: Hsla, size: f32) -> impl IntoElement {
    gpui::div()
        .w(px(size))
        .h(px(size))
        .rounded(px(size / 2.0 + 1.0))
        .bg(color)
        .flex_shrink_0()
}

#[allow(dead_code)]
pub fn icon_box(kind: Icon, size: f32, color: Hsla, box_size: Pixels) -> impl IntoElement {
    gpui::div()
        .w(box_size)
        .h(box_size)
        .flex()
        .items_center()
        .justify_center()
        .child(icon(kind, size, color))
}
