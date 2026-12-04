//! 选题：跨试卷筛题 + 右侧试题篮。

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Window, div, px};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::pages::{question_card, scroll_root};
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_pick(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();

        let q_counts: std::collections::HashMap<String, usize> = self
            .stats
            .per_subject
            .iter()
            .map(|s| (s.key.clone(), s.questions))
            .collect();

        let mut subject_row = div().flex().flex_wrap().items_center().gap(px(6.));
        let this_all = this.clone();
        subject_row = subject_row.child(
            ui::chip("全部学科", self.pick_subject == "all", None).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    this_all.update(cx, |app, cx| {
                        app.pick_subject = "all".into();
                        app.refresh_bank(cx);
                        cx.notify();
                    });
                },
            ),
        );
        for s in self.subjects.iter() {
            let n = q_counts.get(&s.key).copied().unwrap_or(0);
            if n == 0 {
                continue;
            }
            let active = self.pick_subject == s.key;
            let this = this.clone();
            let key = s.key.clone();
            let name = s.name.clone();
            subject_row = subject_row.child(ui::chip(name, active, Some(n)).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    let key = key.clone();
                    this.update(cx, |app, cx| {
                        app.pick_subject = key.clone();
                        app.refresh_bank(cx);
                        cx.notify();
                    });
                },
            ));
        }

        let mut type_row = div().flex().items_center().gap(px(6.));
        for (value, label) in [
            ("", "全部题型"),
            ("choice", "选择题"),
            ("fill", "填空题"),
            ("solve", "解答题"),
        ] {
            let active = self.qtype == value;
            let this = this.clone();
            let value = value.to_string();
            type_row = type_row.child(ui::chip(label, active, None).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    let value = value.clone();
                    this.update(cx, |app, cx| {
                        app.qtype = value.clone();
                        app.refresh_bank(cx);
                        cx.notify();
                    });
                },
            ));
        }

        let bank = self.bank.clone();
        let mut cards = div().flex().flex_col().gap(px(10.)).w_full();
        if bank.is_empty() {
            cards = cards.child(ui::empty_state(
                Icon::Search,
                "没有匹配的题目",
                "试试「全部学科 / 全部题型」，或者清空搜索词",
            ));
        }
        for q in &bank {
            cards = cards.child(question_card(
                q,
                self.expanded.contains(&q.key()),
                true,
                &this,
                cx,
            ));
        }

        let left = div()
            .flex_1()
            .min_w(px(0.))
            .h_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .items_center()
                    .gap(px(6.))
                    .child(subject_row),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(type_row)
                    .child(div().flex_1())
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child(format!("{} 道题", bank.len())),
                    ),
            )
            .child(scroll_root("pick-scroll").child(cards));

        let basket = self.basket.clone();
        let count = basket.len();
        let score: f64 = basket.iter().map(|b| b.score).sum();
        let this_compose = this.clone();
        let this_clear = this.clone();
        let this_remove = this.clone();

        let mut items = div().flex().flex_col().gap(px(7.)).w_full();
        if basket.is_empty() {
            items = items.child(
                div()
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(6.))
                    .py(px(26.))
                    .child(icon(Icon::Cart, 26., theme::text_tertiary()))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::text_secondary())
                            .child("试题篮是空的"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(theme::text_tertiary())
                            .child("在题目卡片上点「加入试题篮」"),
                    ),
            );
        }
        for (i, item) in basket.iter().enumerate() {
            let idx = i;
            let remove_this = this_remove.clone();
            items = items.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .p(px(8.))
                    .rounded(px(8.))
                    .bg(theme::a(0xFFFFFF08))
                    .border_1()
                    .border_color(theme::glass_border_soft())
                    .child(
                        div()
                            .size(px(20.))
                            .rounded(px(6.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme::accent_soft(0x26))
                            .text_size(px(10.))
                            .text_color(theme::accent())
                            .child(format!("{}", i + 1)),
                    )
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(0.))
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(10.5))
                                    .text_color(theme::text_secondary())
                                    .child(ui::one_line(&item.stem, 34)),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(theme::text_tertiary())
                                    .child(format!(
                                        "{} · 第 {} 题",
                                        item.subject_name, item.number
                                    )),
                            ),
                    )
                    .child(
                        div()
                            .cursor_pointer()
                            .hover(|s| s.text_color(theme::danger()))
                            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                                remove_this.update(cx, |app, cx| app.remove_basket(idx, cx));
                            })
                            .child(icon(Icon::Close, 11., theme::text_tertiary())),
                    ),
            );
        }

        let basket_panel = ui::panel()
            .w(px(288.))
            .h_full()
            .flex_shrink_0()
            .p(px(14.))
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
                            .child(icon(Icon::Cart, 14., theme::accent()))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("试题篮"),
                            )
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme::text_tertiary())
                                    .child(format!("{count} 题")),
                            ),
                    )
                    .child(if count > 0 {
                        ui::btn("清空", ui::BtnKind::Ghost, None).on_mouse_down(
                            gpui::MouseButton::Left,
                            move |_, _, cx| {
                                this_clear.update(cx, |app, cx| app.clear_basket(cx));
                            },
                        )
                    } else {
                        div()
                    }),
            )
            .child(ui::divider())
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .id("basket-scroll")
                    .overflow_y_scroll()
                    .pr(px(4.))
                    .child(items),
            )
            .child(ui::divider())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(8.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .text_size(px(11.))
                            .child(div().text_color(theme::text_tertiary()).child("合计"))
                            .child(
                                div()
                                    .text_color(theme::text_primary())
                                    .font_weight(FontWeight::MEDIUM)
                                    .child(if score > 0.0 {
                                        format!("{count} 题 · {score:.1} 分")
                                    } else {
                                        format!("{count} 题")
                                    }),
                            ),
                    )
                    .child(
                        ui::btn("生成组卷", ui::BtnKind::Primary, Some(Icon::Plus))
                            .w_full()
                            .h(px(32.))
                            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                                this_compose.update(cx, |app, cx| app.compose_from_basket(cx));
                            }),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(theme::text_tertiary())
                            .child("按学科分别写入 cp_* / cq_* 表，与网页版「我的组卷」同一份数据"),
                    ),
            )
            .into_any_element();

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .child(left)
            .child(basket_panel)
            .into_any_element()
    }
}
