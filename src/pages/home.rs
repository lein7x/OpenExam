//! Overview page: greeting, library health, subject distribution and recents.

use chrono::Timelike;
use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, px};

use crate::app::{OpenExamApp, Page};
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::pages::paper_row;
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_home(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let hour = chrono::Local::now().hour();
        let greeting = if hour < 6 {
            "夜深了"
        } else if hour < 11 {
            "早上好"
        } else if hour < 14 {
            "中午好"
        } else if hour < 18 {
            "下午好"
        } else {
            "晚上好"
        };
        let today = chrono::Local::now().format("%Y 年 %m 月 %d 日").to_string();

        let stats = self.stats.clone();
        let recent = self.recent.clone();
        let subject_key = self.subject_key.clone();

        let hero_this = this.clone();
        let hero_this2 = this.clone();

        let hero = div()
            .w_full()
            .h(px(136.))
            .p(px(20.))
            .rounded(px(18.))
            .bg(theme::grad(120., 0x2C3A63E6, 0x4B3670CC))
            .border_1()
            .border_color(theme::a(0xFFFFFF30))
            .shadow(theme::floating_shadow())
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(7.))
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(format!("{greeting}，Lein")),
                    )
                    .child(
                        div()
                            .text_size(px(11.5))
                            .text_color(theme::a(0xD6DDF0CC))
                            .child(format!(
                                "{today} · 题库里已有 {} 份试卷、{} 道题",
                                stats.papers, stats.questions
                            )),
                    )
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(5.))
                            .text_size(px(10.))
                            .text_color(theme::a(0xD6DDF099))
                            .child(icon(Icon::Sparkle, 11., theme::a(0x9FD0FFff)))
                            .child("本地 SQLite · 与网页版共用同一份数据"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .child(
                        ui::btn("开始选题", ui::BtnKind::Primary, Some(Icon::List))
                            .h(px(32.))
                            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                                hero_this.update(cx, |app, cx| app.go(Page::Pick, cx));
                            }),
                    )
                    .child(
                        ui::btn("浏览真题卷", ui::BtnKind::Secondary, Some(Icon::FileText))
                            .h(px(32.))
                            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                                hero_this2.update(cx, |app, cx| app.go(Page::Papers, cx));
                            }),
                    ),
            );

        let cards = div()
            .flex()
            .gap(px(10.))
            .w_full()
            .child(ui::stat_card(
                "试卷",
                format!("{}", stats.papers),
                format!("{} 个学科有内容", stats.subjects),
                theme::accent(),
                Icon::FileText,
            ))
            .child(ui::stat_card(
                "题目",
                format!("{}", stats.questions),
                format!(
                    "平均每卷 {} 题",
                    if stats.papers > 0 {
                        stats.questions / stats.papers
                    } else {
                        0
                    }
                ),
                theme::teal(),
                Icon::List,
            ))
            .child(ui::stat_card(
                "讲义",
                format!("{}", stats.handouts),
                "本地草稿，不进云同步".into(),
                theme::purple(),
                Icon::Book,
            ))
            .child(ui::stat_card(
                "题干字数",
                if stats.chars >= 10000 {
                    format!("{:.1} 万", stats.chars as f64 / 10000.0)
                } else {
                    format!("{}", stats.chars)
                },
                "纯文本统计，不含图片".into(),
                theme::warning(),
                Icon::Sparkle,
            ));

        let max_q = stats
            .per_subject
            .iter()
            .map(|s| s.questions)
            .max()
            .unwrap_or(0)
            .max(1);
        let mut dist = div().flex().flex_col().gap(px(9.));
        if stats.per_subject.is_empty() {
            dist = dist.child(ui::empty_state(
                Icon::Info,
                "还没有试题",
                "打开一份题库，或创建示例题库",
            ));
        }
        for s in stats.per_subject.iter().take(6) {
            let ratio = s.questions as f32 / max_q as f32;
            let bar_w = (ratio * 170.0).max(3.0);
            dist = dist.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(
                        div()
                            .w(px(74.))
                            .text_size(px(10.5))
                            .text_color(theme::text_secondary())
                            .child(s.name.clone()),
                    )
                    .child(
                        div()
                            .flex_1()
                            .h(px(7.))
                            .rounded(px(4.))
                            .bg(theme::a(0xFFFFFF0D))
                            .child(
                                div()
                                    .w(px(bar_w))
                                    .h(px(7.))
                                    .rounded(px(4.))
                                    .bg(theme::accent_soft(0xCC)),
                            ),
                    )
                    .child(
                        div()
                            .w(px(48.))
                            .flex()
                            .justify_end()
                            .text_size(px(10.))
                            .text_color(theme::text_tertiary())
                            .child(format!("{} 题", s.questions)),
                    ),
            );
        }

        let mut recent_list = div().flex().flex_col();
        if recent.is_empty() {
            recent_list = recent_list.child(ui::empty_state(
                Icon::FileText,
                "暂无试卷",
                "点击右上角创建示例题库",
            ));
        }
        for p in recent.iter().take(5) {
            recent_list = recent_list.child(paper_row(p, &this, false));
        }

        let dist_panel = ui::panel().p(px(16.)).flex_1().min_w(px(300.)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(12.))
                .child(ui::section_title(
                    "学科分布",
                    Some(format!("{} 个学科", stats.subjects)),
                    None,
                ))
                .child(dist),
        );

        let recent_panel = ui::panel().p(px(16.)).flex_1().min_w(px(340.)).child(
            div()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(
                            div()
                                .text_size(px(14.))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child("最近更新"),
                        )
                        .child(
                            div()
                                .text_size(px(10.5))
                                .text_color(theme::accent())
                                .cursor_pointer()
                                .on_mouse_down(gpui::MouseButton::Left, {
                                    let this = this.clone();
                                    move |_, _, cx| {
                                        this.update(cx, |app, cx| app.go(Page::Papers, cx));
                                    }
                                })
                                .child("全部真题卷 →"),
                        ),
                )
                .child(div().h(px(4.)))
                .child(recent_list),
        );

        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.))
            .pb(px(10.))
            .pr(px(4.))
            .child(hero)
            .child(cards)
            .child(
                div()
                    .flex()
                    .gap(px(12.))
                    .items_start()
                    .child(dist_panel)
                    .child(recent_panel),
            )
            .child(self.home_subject_hint(subject_key, &stats))
            .into_any_element()
    }

    fn home_subject_hint(&self, subject_key: String, stats: &crate::models::Stats) -> Div {
        let focus = self
            .subjects
            .iter()
            .find(|s| s.key == subject_key)
            .map(|s| s.name.clone())
            .unwrap_or_else(|| "全部学科".into());
        let q = stats
            .per_subject
            .iter()
            .find(|s| s.key == subject_key)
            .map(|s| s.questions)
            .unwrap_or(0);
        div()
            .w_full()
            .p(px(14.))
            .rounded(px(theme::RADIUS_PANEL))
            .bg(theme::a(0xFFFFFF08))
            .border_1()
            .border_color(theme::glass_border_soft())
            .flex()
            .items_center()
            .gap(px(10.))
            .child(icon(Icon::Info, 14., theme::text_tertiary()))
            .child(
                div()
                    .text_size(px(11.))
                    .text_color(theme::text_secondary())
                    .child(format!(
                        "当前聚焦「{focus}」，共 {q} 道题。左上角「选题」按题型和关键词筛题，挑中的题会进入试题篮。"
                    )),
            )
    }
}
