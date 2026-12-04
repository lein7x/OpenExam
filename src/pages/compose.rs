//! 我的组卷：cp_* 表里的试卷列表。

use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, Window, div, px};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_compose(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let composed = self.composed.clone();

        let mut list = div().flex().flex_col().w_full();
        if composed.is_empty() {
            list = list.child(ui::empty_state(
                Icon::Layers,
                "还没有组卷",
                "去「选题」挑几道题，再点右侧的「生成组卷」",
            ));
        }
        for p in &composed {
            list = list.child(composed_row(p, &this));
        }

        div()
            .size_full()
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(
                div().flex().items_center().justify_between().child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(10.5))
                        .text_color(theme::text_tertiary())
                        .child(icon(Icon::Info, 12., theme::text_tertiary()))
                        .child("组卷按学科分别存放在 cp_* / cq_* 表，可直接在网页版继续编辑"),
                ),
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
                            .child(div().flex_1().child(format!("{} 份组卷", composed.len())))
                            .child(div().w(px(64.)).flex().justify_end().child("题量"))
                            .child(div().w(px(70.)).flex().justify_end().child("创建")),
                    )
                    .child(
                        div()
                            .id("compose-scroll")
                            .flex_1()
                            .min_h(px(0.))
                            .overflow_y_scroll()
                            .child(list),
                    ),
            )
            .into_any_element()
    }
}

fn composed_row(p: &crate::models::Paper, this: &gpui::Entity<OpenExamApp>) -> Div {
    let key = p.subject_key.clone();
    let id = p.id.clone();
    let this = this.clone();
    div()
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
                app.open_paper(key.clone(), id.clone(), true, cx)
            });
        })
        .child(
            div()
                .w(px(36.))
                .h(px(36.))
                .rounded(px(9.))
                .bg(theme::purple().opacity(0.16))
                .flex()
                .items_center()
                .justify_center()
                .child(icon(Icon::Layers, 15., theme::purple())),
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
                        .font_weight(FontWeight::MEDIUM)
                        .child(p.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(10.))
                        .text_color(theme::text_tertiary())
                        .child(p.subject_name.clone())
                        .child(ui::tag_soft("我的组卷")),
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
                .child(ui::fmt_date(&p.created_at)),
        )
}
