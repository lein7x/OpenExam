//! 真题卷列表：学段 / 学科筛选 + 虚表滚动。

use gpui::prelude::*;
use gpui::{AnyElement, Context, Window, div, px, uniform_list};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::Icon;
use crate::pages::paper_row;
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_papers(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();

        let counts: std::collections::HashMap<String, usize> = self
            .stats
            .per_subject
            .iter()
            .map(|s| (s.key.clone(), s.papers))
            .collect();

        let mut stage_row = div().flex().items_center().gap(px(6.));
        for stage in ["全部", "小学", "初中", "高中"] {
            let active = self.paper_stage == stage;
            let this = this.clone();
            let stage = stage.to_string();
            stage_row = stage_row.child(ui::chip(stage.clone(), active, None).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    this.update(cx, |app, cx| {
                        app.paper_stage = stage.clone();
                        app.refresh_papers(cx);
                        cx.notify();
                    });
                },
            ));
        }

        let mut subject_row = div().flex().flex_wrap().items_center().gap(px(6.));
        let this_all = this.clone();
        subject_row = subject_row.child(
            ui::chip("全部学科", self.subject_key == "all", None).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    this_all.update(cx, |app, cx| {
                        app.subject_key = "all".into();
                        app.refresh_papers(cx);
                        cx.notify();
                    });
                },
            ),
        );
        for s in self.subjects.iter() {
            let n = counts.get(&s.key).copied().unwrap_or(0);
            if n == 0 {
                continue;
            }
            if self.paper_stage != "全部" && s.stage != self.paper_stage {
                continue;
            }
            let active = self.subject_key == s.key;
            let this = this.clone();
            let key = s.key.clone();
            let name = s.name.clone();
            subject_row = subject_row.child(ui::chip(name, active, Some(n)).on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    let key = key.clone();
                    this.update(cx, |app, cx| {
                        app.subject_key = key.clone();
                        app.refresh_papers(cx);
                        cx.notify();
                    });
                },
            ));
        }

        let papers = self.papers.clone();
        let label = self.subject_label();
        let total = papers.len();
        let this_rows = this.clone();

        let list = if papers.is_empty() {
            ui::empty_state(
                Icon::FileText,
                "没有匹配的试卷",
                "换个关键词，或切到「全部学科」",
            )
            .into_any_element()
        } else {
            uniform_list("paper-list", papers.len(), move |range, _window, _cx| {
                papers[range]
                    .iter()
                    .map(|p| paper_row(p, &this_rows, false).into_any_element())
                    .collect::<Vec<_>>()
            })
            .h_full()
            .into_any_element()
        };

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .flex_wrap()
                    .child(stage_row)
                    .child(div().w(px(1.)).h(px(18.)).bg(theme::divider()))
                    .child(subject_row),
            )
            .child(
                ui::panel()
                    .flex_1()
                    .min_h(px(0.))
                    .flex()
                    .flex_col()
                    .child(
                        div()
                            .h(px(38.))
                            .px(px(14.))
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .border_b_1()
                            .border_color(theme::divider())
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child(div().w(px(36.)))
                            .child(div().flex_1().child(format!("{} · {total} 份", label)))
                            .child(div().w(px(64.)).flex().justify_end().child("题量"))
                            .child(div().w(px(70.)).flex().justify_end().child("更新")),
                    )
                    .child(div().flex_1().min_h(px(0.)).child(list)),
            )
            .into_any_element()
    }
}
