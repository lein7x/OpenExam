//! Shared glass widgets: panels, buttons, chips, tags, stat cards, rich text.

use gpui::prelude::*;
use gpui::{AnyElement, Div, Entity, FontWeight, Hsla, SharedString, div, px};

use crate::icons::{Icon, icon};
use crate::text_input::TextInput;
use crate::theme;

pub fn panel() -> Div {
    div()
        .bg(theme::glass())
        .border_1()
        .border_color(theme::glass_border())
        .rounded(px(theme::RADIUS_PANEL))
        .shadow(theme::panel_shadow())
}

pub fn panel_flat() -> Div {
    div()
        .bg(theme::glass())
        .border_1()
        .border_color(theme::glass_border_soft())
        .rounded(px(theme::RADIUS_PANEL))
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BtnKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Link,
}

pub fn btn(label: impl Into<SharedString>, kind: BtnKind, icon_kind: Option<Icon>) -> Div {
    let label = label.into();
    let mut d = div()
        .h(px(30.))
        .px(px(12.))
        .rounded(px(theme::RADIUS_CONTROL))
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.5))
        .font_weight(FontWeight::MEDIUM)
        .cursor_pointer()
        .whitespace_nowrap();

    let fg = match kind {
        BtnKind::Primary => theme::text_on_accent(),
        BtnKind::Secondary => theme::text_primary(),
        BtnKind::Ghost => theme::text_secondary(),
        BtnKind::Danger => theme::danger(),
        BtnKind::Link => theme::accent(),
    };

    d = match kind {
        BtnKind::Primary => d.bg(theme::accent()).hover(|s| s.bg(theme::a(0x3A9BFFff))),
        BtnKind::Secondary => d
            .bg(theme::glass_strong())
            .border_1()
            .border_color(theme::glass_border())
            .hover(|s| s.bg(theme::glass_hover())),
        BtnKind::Ghost => d.hover(|s| s.bg(theme::glass())),
        BtnKind::Danger => d
            .bg(theme::a(0xFF453A14))
            .border_1()
            .border_color(theme::a(0xFF453A40))
            .hover(|s| s.bg(theme::a(0xFF453A26))),
        BtnKind::Link => d.px(px(6.)).hover(|s| s.bg(theme::accent_soft(0x1A))),
    };

    if let Some(k) = icon_kind {
        d = d.child(icon(k, 13., fg));
    }
    d.text_color(fg).child(label)
}

pub fn icon_btn(kind: Icon, tooltip_hint: &'static str) -> Div {
    let _ = tooltip_hint;
    div()
        .size(px(28.))
        .rounded(px(8.))
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(|s| s.bg(theme::glass_hover()))
        .child(icon(kind, 15., theme::text_secondary()))
}

pub fn chip(label: impl Into<SharedString>, active: bool, count: Option<usize>) -> Div {
    let label = label.into();
    let mut d = div()
        .h(px(26.))
        .px(px(10.))
        .rounded(px(13.))
        .flex()
        .items_center()
        .gap(px(5.))
        .text_size(px(12.))
        .cursor_pointer()
        .whitespace_nowrap();
    if active {
        d = d
            .bg(theme::accent())
            .text_color(theme::text_on_accent())
            .font_weight(FontWeight::MEDIUM);
    } else {
        d = d
            .bg(theme::glass())
            .border_1()
            .border_color(theme::glass_border_soft())
            .text_color(theme::text_secondary())
            .hover(|s| s.bg(theme::glass_hover()).text_color(theme::text_primary()));
    }
    d = d.child(label);
    if let Some(c) = count {
        let color = if active {
            theme::a(0xFFFFFFB3)
        } else {
            theme::text_tertiary()
        };
        d = d.child(
            div()
                .text_size(px(10.5))
                .text_color(color)
                .child(format!("{c}")),
        );
    }
    d
}

pub fn tag(text: impl Into<SharedString>, color: Hsla) -> Div {
    div()
        .h(px(20.))
        .px(px(7.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .text_size(px(10.5))
        .font_weight(FontWeight::MEDIUM)
        .text_color(color)
        .bg(color.opacity(0.14))
        .child(text.into())
}

pub fn tag_soft(text: impl Into<SharedString>) -> Div {
    div()
        .h(px(20.))
        .px(px(7.))
        .rounded(px(6.))
        .flex()
        .items_center()
        .text_size(px(10.5))
        .text_color(theme::text_secondary())
        .bg(theme::a(0xFFFFFF14))
        .child(text.into())
}

pub fn search_box(input: Entity<TextInput>, width: f32, cx: &mut gpui::App) -> Div {
    let handle = input.read(cx).handle();
    div()
        .w(px(width))
        .h(px(32.))
        .px(px(10.))
        .rounded(px(9.))
        .flex()
        .items_center()
        .gap(px(7.))
        .bg(theme::a(0x00000026))
        .border_1()
        .border_color(theme::glass_border_soft())
        .hover(|s| s.border_color(theme::glass_border()))
        .cursor_text()
        .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
            window.focus(&handle);
            cx.stop_propagation();
        })
        .child(icon(Icon::Search, 13., theme::text_tertiary()))
        .child(div().flex_1().child(input))
}

pub fn stat_card(
    label: &'static str,
    value: String,
    hint: String,
    accent: Hsla,
    icon_kind: Icon,
) -> Div {
    div()
        .flex_1()
        .min_w(px(150.))
        .p(px(14.))
        .rounded(px(theme::RADIUS_PANEL))
        .bg(theme::grad(160., 0xFFFFFF1A, 0xFFFFFF08))
        .border_1()
        .border_color(theme::glass_border_soft())
        .shadow(theme::panel_shadow())
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(
            div()
                .flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_size(px(11.5))
                        .text_color(theme::text_secondary())
                        .child(label),
                )
                .child(
                    div()
                        .size(px(22.))
                        .rounded(px(7.))
                        .bg(accent.opacity(0.16))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(icon(icon_kind, 12., accent)),
                ),
        )
        .child(
            div()
                .text_size(px(26.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme::text_primary())
                .child(value),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(theme::text_tertiary())
                .child(hint),
        )
}

pub fn section_title(title: &'static str, hint: Option<String>, right: Option<AnyElement>) -> Div {
    let mut row = div().flex().items_end().justify_between().w_full().child(
        div()
            .flex()
            .items_center()
            .gap(px(8.))
            .child(
                div()
                    .text_size(px(14.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme::text_primary())
                    .child(title),
            )
            .when_some(hint, |d, hint| {
                d.child(
                    div()
                        .text_size(px(11.))
                        .text_color(theme::text_tertiary())
                        .child(hint),
                )
            }),
    );
    if let Some(right) = right {
        row = row.child(right);
    }
    row
}

pub fn divider() -> Div {
    div().h(px(1.)).w_full().bg(theme::divider())
}

pub fn empty_state(icon_kind: Icon, title: &'static str, hint: &'static str) -> Div {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.))
        .py(px(40.))
        .w_full()
        .child(icon(icon_kind, 30., theme::text_tertiary()))
        .child(
            div()
                .text_size(px(13.))
                .text_color(theme::text_secondary())
                .child(title),
        )
        .child(
            div()
                .text_size(px(11.))
                .text_color(theme::text_tertiary())
                .child(hint),
        )
}

pub fn fmt_date(iso: &str) -> String {
    let day: String = iso.chars().take(10).collect();
    if day.len() == 10 {
        day.replace('-', ".")
    } else {
        "—".to_string()
    }
}

/// LaTeX delimiters are removed for the first slice; real typesetting lands with
/// `ratex-gpui` in phase 2 (see docs/ARCHITECTURE.md).
pub fn rich_text(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '\\' {
            if let Some(next) = chars.peek().copied() {
                if next == '(' || next == ')' || next == '[' || next == ']' {
                    chars.next();
                    continue;
                }
            }
            out.push(c);
        } else if c == '$' {
            continue;
        } else {
            out.push(c);
        }
    }
    out
}

/// Split `stem` into a title-ish first line and the rest, used by dense lists.
pub fn one_line(text: &str, max_chars: usize) -> String {
    let cleaned = rich_text(text)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    if cleaned.chars().count() <= max_chars {
        cleaned
    } else {
        let mut out: String = cleaned.chars().take(max_chars).collect();
        out.push('…');
        out
    }
}

pub fn paper_type_color(exam_type: &str) -> Hsla {
    if exam_type.contains("高考") {
        theme::accent()
    } else if exam_type.contains("模拟") || exam_type.contains("一模") || exam_type.contains("二模")
    {
        theme::purple()
    } else if exam_type.contains("CIE") || exam_type.contains("剑桥") {
        theme::teal()
    } else if exam_type.contains("竞赛") {
        theme::warning()
    } else {
        theme::text_secondary()
    }
}
