//! Page modules and shared row / card builders.

pub mod compose;
pub mod detail;
pub mod handouts;
pub mod home;
pub mod papers;
pub mod pick;
pub mod settings;

use gpui::prelude::*;
use gpui::{Div, Entity, SharedString, div, px};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::models::{Paper, Question};
use crate::theme;

pub(crate) fn fmt_score(score: f64) -> String {
    if score <= 0.0 {
        "—".into()
    } else if (score - score.round()).abs() < 0.01 {
        format!("{} 分", score.round() as i64)
    } else {
        format!("{score:.1} 分")
    }
}

pub(crate) fn difficulty_label(d: Option<f64>) -> (&'static str, gpui::Hsla) {
    match d {
        Some(v) if v >= 0.75 => ("易", theme::success()),
        Some(v) if v >= 0.5 => ("中", theme::warning()),
        Some(_) => ("难", theme::danger()),
        None => ("未标", theme::text_tertiary()),
    }
}

pub(crate) fn paper_row(p: &Paper, this: &Entity<OpenExamApp>, opening: bool) -> Div {
    let key = p.subject_key.clone();
    let id = p.id.clone();
    let this = this.clone();
    let mut row = div()
        .h(px(68.))
        .px(px(14.))
        .flex()
        .items_center()
        .gap(px(12.))
        .border_b_1()
        .border_color(theme::divider())
        .cursor_pointer()
        .hover(|s| s.bg(theme::glass()))
        .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
            this.update(cx, |app, cx| {
                app.open_paper(key.clone(), id.clone(), false, cx)
            });
        });

    row = row
        .child(
            div()
                .w(px(36.))
                .h(px(36.))
                .rounded(px(9.))
                .bg(theme::accent_soft(if opening { 0x26 } else { 0x0F }))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::FileText, 15., theme::accent())),
        )
        .child(
            div()
                .flex_1()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(3.))
                .child(
                    div()
                        .text_size(px(12.5))
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .text_color(theme::text_primary())
                        .child(p.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(10.))
                        .text_color(theme::text_tertiary())
                        .child(p.meta_line())
                        .when(!p.exam_type.is_empty(), |d| {
                            d.child(
                                div()
                                    .h(px(16.))
                                    .px(px(5.))
                                    .rounded(px(5.))
                                    .flex()
                                    .items_center()
                                    .text_size(px(9.5))
                                    .text_color(ui::paper_type_color(&p.exam_type))
                                    .bg(ui::paper_type_color(&p.exam_type).opacity(0.13))
                                    .child(p.exam_type.clone()),
                            )
                        })
                        .child(
                            div()
                                .text_size(px(9.5))
                                .text_color(theme::text_tertiary())
                                .child(p.subject_name.clone()),
                        ),
                ),
        )
        .child(
            div()
                .w(px(64.))
                .flex()
                .justify_end()
                .text_size(px(11.))
                .text_color(theme::text_secondary())
                .child(format!("{} 题", p.question_count)),
        )
        .child(
            div()
                .w(px(70.))
                .flex()
                .justify_end()
                .text_size(px(11.))
                .text_color(theme::text_tertiary())
                .child(ui::fmt_date(&p.updated_at)),
        );

    row
}

pub(crate) fn question_card(
    q: &Question,
    expanded: bool,
    show_source: bool,
    this: &Entity<OpenExamApp>,
    _cx: &mut gpui::Context<OpenExamApp>,
) -> Div {
    let key = q.key();
    let q_add = q.clone();
    let this_add = this.clone();
    let this_toggle = this.clone();
    let this_source = this.clone();
    let source_key = q.subject_key.clone();
    let source_paper = q.paper_id.clone();
    let source_title = q.paper_title.clone();

    let mut card = ui::panel_flat()
        .p(px(14.))
        .flex()
        .flex_col()
        .gap(px(9.))
        .hover(|s| s.border_color(theme::glass_border()));

    let header = div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .size(px(24.))
                .rounded(px(7.))
                .flex()
                .items_center()
                .justify_center()
                .bg(theme::accent_soft(0x26))
                .text_size(px(11.5))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .text_color(theme::accent())
                .child(format!("{}", q.number)),
        )
        .child(ui::tag(q.qtype_label(), theme::accent()))
        .child(
            div()
                .text_size(px(10.5))
                .text_color(theme::text_tertiary())
                .child(fmt_score(q.score)),
        )
        .child(div().flex_1())
        .child(
            ui::btn("加入试题篮", ui::BtnKind::Ghost, Some(Icon::Plus)).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    this_add.update(cx, |app, cx| app.add_to_basket(&q_add, cx));
                },
            ),
        );

    card = card.child(header);

    if show_source && !source_title.is_empty() {
        let this = this_source.clone();
        card = card.child(
            div()
                .flex()
                .items_center()
                .gap(px(5.))
                .text_size(px(10.))
                .text_color(theme::text_tertiary())
                .cursor_pointer()
                .hover(|s| s.text_color(theme::accent()))
                .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                    this.update(cx, |app, cx| {
                        app.open_paper(source_key.clone(), source_paper.clone(), false, cx)
                    });
                })
                .child(icon(Icon::FileText, 10., theme::text_tertiary()))
                .child(format!("{source_title} · 第 {} 题", q.number)),
        );
    }

    card = card.child(
        div()
            .text_size(px(13.))
            .line_height(px(21.))
            .text_color(theme::text_primary())
            .child(ui::rich_text(&q.stem)),
    );

    if !q.options.is_empty() {
        let mut grid = div().flex().flex_col().gap(px(4.));
        let mut i = 0;
        while i < q.options.len() {
            let letter_a = (b'A' + i as u8) as char;
            let letter_b = (b'A' + (i + 1) as u8) as char;
            let mut row = div().flex().gap(px(18.)).child(
                div()
                    .flex_1()
                    .flex()
                    .gap(px(6.))
                    .text_size(px(11.5))
                    .line_height(px(18.))
                    .text_color(theme::text_secondary())
                    .child(
                        div()
                            .w(px(14.))
                            .text_color(theme::text_tertiary())
                            .child(letter_a.to_string()),
                    )
                    .child(ui::rich_text(&q.options[i])),
            );
            if i + 1 < q.options.len() {
                row = row.child(
                    div()
                        .flex_1()
                        .flex()
                        .gap(px(6.))
                        .text_size(px(11.5))
                        .line_height(px(18.))
                        .text_color(theme::text_secondary())
                        .child(
                            div()
                                .w(px(14.))
                                .text_color(theme::text_tertiary())
                                .child(letter_b.to_string()),
                        )
                        .child(ui::rich_text(&q.options[i + 1])),
                );
            }
            grid = grid.child(row);
            i += 2;
        }
        card = card.child(grid);
    }

    if !q.analysis.is_empty() {
        let mut foot = div()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_size(px(10.5))
            .text_color(theme::text_tertiary())
            .cursor_pointer()
            .hover(|s| s.text_color(theme::text_secondary()))
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                let key = key.clone();
                this_toggle.update(cx, |app, cx| app.toggle_analysis(key, cx));
            })
            .child(icon(Icon::ChevronDown, 11., theme::text_tertiary()))
            .child(if expanded {
                "收起解析"
            } else {
                "查看解析"
            });
        if expanded {
            foot = foot.child(div().flex_1()).child(
                div()
                    .text_size(px(10.))
                    .text_color(theme::text_tertiary())
                    .child("解析"),
            );
        }
        card = card.child(foot);
        if expanded {
            card = card.child(
                div()
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(theme::a(0x0000002E))
                    .border_1()
                    .border_color(theme::glass_border_soft())
                    .text_size(px(11.5))
                    .line_height(px(19.))
                    .text_color(theme::text_secondary())
                    .child(ui::rich_text(&q.analysis)),
            );
        }
    }

    let mut footer = div().flex().items_center().gap(px(5.)).flex_wrap();
    if !q.chapter.is_empty() {
        footer = footer.child(ui::tag_soft(q.chapter.clone()));
    }
    for point in q.points.iter().take(3) {
        footer = footer.child(ui::tag_soft(point.clone()));
    }
    let (label, color) = difficulty_label(q.difficulty);
    footer = footer.child(ui::tag(label, color));
    card = card.child(footer);

    card
}

pub(crate) fn scroll_root(id: &'static str) -> gpui::Stateful<Div> {
    div()
        .id(SharedString::from(id))
        .flex_1()
        .min_h(px(0.))
        .w_full()
        .overflow_y_scroll()
        .pr(px(6.))
        .flex()
        .flex_col()
        .gap(px(10.))
}
