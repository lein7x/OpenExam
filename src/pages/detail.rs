//! 试卷 / 组卷详情：左侧元数据，右侧题目流。

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Window, div, px};

use crate::app::{OpenExamApp, Page};
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::pages::{difficulty_label, fmt_score, question_card, scroll_root};
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_detail(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(detail) = self.detail.clone() else {
            return div()
                .size_full()
                .child(ui::empty_state(
                    Icon::Info,
                    "没有打开的试卷",
                    "回到真题卷列表再选一份",
                ))
                .into_any_element();
        };
        let this = cx.entity();
        let expanded = self.expanded.clone();
        let paper = detail.paper.clone();
        let composed = detail.composed;

        let back_page = if composed {
            Page::Compose
        } else {
            Page::Papers
        };
        let back_this = this.clone();
        let back = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .child(
                ui::btn("返回", ui::BtnKind::Ghost, Some(Icon::ArrowLeft)).on_mouse_down(
                    gpui::MouseButton::Left,
                    move |_, _, cx| {
                        back_this.update(cx, |app, cx| app.go(back_page, cx));
                    },
                ),
            )
            .child(
                div()
                    .text_size(px(10.5))
                    .text_color(theme::text_tertiary())
                    .child(if composed {
                        "我的组卷".to_string()
                    } else {
                        paper.subject_name.clone()
                    }),
            );

        let total_score: f64 = detail.questions.iter().map(|q| q.score).sum();
        let avg_diff: f64 = if detail.questions.is_empty() {
            0.0
        } else {
            detail
                .questions
                .iter()
                .filter_map(|q| q.difficulty)
                .sum::<f64>()
                / detail
                    .questions
                    .iter()
                    .filter_map(|q| q.difficulty)
                    .count()
                    .max(1) as f64
        };
        let avg_score = if detail.questions.is_empty() {
            0.0
        } else {
            total_score / detail.questions.len() as f64
        };
        let (diff_text, diff_color) =
            difficulty_label(if avg_diff > 0.0 { Some(avg_diff) } else { None });

        let all_this = this.clone();
        let add_all = detail.questions.clone();
        let add_all_btn = ui::btn("全部加入试题篮", ui::BtnKind::Primary, Some(Icon::Cart))
            .w_full()
            .h(px(32.))
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                let questions = add_all.clone();
                all_this.update(cx, |app, cx| {
                    let mut n = 0;
                    for q in &questions {
                        if !app.basket.iter().any(|b| {
                            b.paper_id == q.paper_id
                                && b.number == q.number
                                && b.subject_key == q.subject_key
                        }) {
                            app.basket.push(crate::models::BasketItem::from_question(q));
                            n += 1;
                        }
                    }
                    app.save_basket_public();
                    app.toast = Some((format!("已加入 {n} 道题"), false));
                    cx.notify();
                });
            });

        let del_this = this.clone();
        let del_key = paper.subject_key.clone();
        let del_id = paper.id.clone();
        let mut actions = div().flex().flex_col().gap(px(7.)).child(add_all_btn);
        if composed {
            actions = actions.child(
                ui::btn("删除这份组卷", ui::BtnKind::Danger, Some(Icon::Trash))
                    .w_full()
                    .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                        let key = del_key.clone();
                        let id = del_id.clone();
                        del_this.update(cx, |app, cx| {
                            if let Some(db) = app.db.as_mut() {
                                db.delete_composed(&key, &id).ok();
                            }
                            app.refresh_composed(cx);
                            app.go(Page::Compose, cx);
                        });
                    }),
            );
        }

        let meta_row = |label: &'static str, value: String| {
            div()
                .flex()
                .items_center()
                .justify_between()
                .py(px(3.))
                .text_size(px(11.))
                .child(div().text_color(theme::text_tertiary()).child(label))
                .child(
                    div()
                        .text_color(theme::text_primary())
                        .font_weight(FontWeight::MEDIUM)
                        .child(value),
                )
        };

        let meta = ui::panel()
            .w(px(288.))
            .h_full()
            .flex_shrink_0()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(12.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(px(16.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .line_height(px(23.))
                            .child(paper.title.clone()),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .flex_wrap()
                            .child(ui::tag(paper.subject_name.clone(), theme::accent()))
                            .when(!paper.exam_type.is_empty(), |d| {
                                d.child(ui::tag(
                                    paper.exam_type.clone(),
                                    ui::paper_type_color(&paper.exam_type),
                                ))
                            })
                            .when(!composed, |d| d.child(ui::tag_soft("真题卷")))
                            .when(composed, |d| d.child(ui::tag_soft("我的组卷"))),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child(paper.meta_line()),
                    ),
            )
            .child(ui::divider())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(meta_row("题目", format!("{} 题", detail.questions.len())))
                    .child(meta_row("总分", fmt_score(total_score)))
                    .child(meta_row("平均每题", fmt_score(avg_score)))
                    .child(meta_row("平均难度", diff_text.to_string())),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .p(px(8.))
                    .rounded(px(8.))
                    .bg(theme::a(0xFFFFFF08))
                    .text_size(px(10.))
                    .text_color(theme::text_secondary())
                    .child(icon(Icon::Info, 12., diff_color))
                    .child(format!(
                        "难度 {:.2} · 0.9 最易，0.1 最难",
                        if avg_diff > 0.0 { avg_diff } else { 0.0 }
                    )),
            )
            .child(div().flex_1())
            .child(actions)
            .into_any_element();

        let mut cards = div().flex().flex_col().gap(px(10.)).w_full();
        if detail.questions.is_empty() {
            cards = cards.child(ui::empty_state(
                Icon::List,
                "这份卷子还没有题目",
                "在网页版录题后，这里会自动出现",
            ));
        }
        for q in &detail.questions {
            cards = cards.child(question_card(
                q,
                expanded.contains(&q.key()),
                false,
                &this,
                cx,
            ));
        }

        let right = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(6.))
                            .text_size(px(11.))
                            .text_color(theme::text_tertiary())
                            .child(icon(Icon::List, 12., theme::text_tertiary()))
                            .child(format!("{} 道题", detail.questions.len())),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child("题干按原顺序排版"),
                    ),
            )
            .child(scroll_root("detail-scroll").child(cards))
            .into_any_element();

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(back)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .gap(px(12.))
                    .child(meta)
                    .child(right),
            )
            .into_any_element()
    }
}

impl OpenExamApp {
    pub(crate) fn save_basket_public(&self) {
        if let Some(parent) = crate::app::config_dir().as_path().parent() {
            let _ = parent;
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.basket) {
            let dir = crate::app::config_dir();
            std::fs::create_dir_all(&dir).ok();
            std::fs::write(dir.join("basket.json"), s).ok();
        }
    }
}
