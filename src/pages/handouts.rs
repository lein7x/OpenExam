//! 讲义：左侧列表，右侧 Markdown 预览。

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Window, div, px};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::theme;

impl OpenExamApp {
    pub(crate) fn open_handout(&mut self, id: String, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else { return };
        self.handout_open = db.handout(&id).ok().flatten();
        cx.notify();
    }

    pub(crate) fn render_handouts(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let handouts = self.handouts.clone();
        let open = self.handout_open.clone();
        let open_id = open.as_ref().map(|h| h.id.clone()).unwrap_or_default();

        let mut list = div().flex().flex_col().w_full();
        if handouts.is_empty() {
            list = list.child(ui::empty_state(
                Icon::Book,
                "还没有讲义",
                "讲义由网页版编辑，这里只读预览",
            ));
        }
        for h in &handouts {
            let active = h.id == open_id;
            let this_row = this.clone();
            let id = h.id.clone();
            let mut row = div()
                .flex()
                .flex_col()
                .gap(px(3.))
                .p(px(10.))
                .rounded(px(9.))
                .cursor_pointer()
                .border_1()
                .border_color(if active {
                    theme::accent_soft(0x55)
                } else {
                    theme::a(0x00000000)
                })
                .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                    let id = id.clone();
                    this_row.update(cx, |app, cx| app.open_handout(id.clone(), cx));
                })
                .child(
                    div()
                        .text_size(px(11.5))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if active {
                            theme::accent()
                        } else {
                            theme::text_primary()
                        })
                        .child(h.title.clone()),
                )
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(6.))
                        .text_size(px(9.5))
                        .text_color(theme::text_tertiary())
                        .child(h.subject.clone())
                        .child(format!("{} 图", h.cover_count))
                        .child(ui::fmt_date(&h.updated_at)),
                );
            if active {
                row = row.bg(theme::accent_soft(0x1E));
            } else {
                row = row.hover(|s| s.bg(theme::glass()));
            }
            list = list.child(row);
        }

        let left = ui::panel()
            .w(px(258.))
            .h_full()
            .flex_shrink_0()
            .p(px(12.))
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
                            .text_size(px(12.5))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("讲义列表"),
                    )
                    .child(
                        div()
                            .text_size(px(9.5))
                            .text_color(theme::text_tertiary())
                            .child(format!("{} 份", handouts.len())),
                    ),
            )
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .id("handout-list")
                    .overflow_y_scroll()
                    .child(list),
            )
            .into_any_element();

        let export_this = this.clone();
        let body = if let Some(h) = &open {
            let mut content = div().flex().flex_col().gap(px(6.)).w_full();
            for line in h.content.lines() {
                content = content.child(md_line(line));
            }
            div()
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
                                .flex_col()
                                .gap(px(3.))
                                .child(
                                    div()
                                        .text_size(px(17.))
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .child(h.title.clone()),
                                )
                                .child(
                                    div()
                                        .text_size(px(10.))
                                        .text_color(theme::text_tertiary())
                                        .child(format!(
                                            "{} · 更新于 {} · {} 个封面占位",
                                            h.subject,
                                            ui::fmt_date(&h.updated_at),
                                            h.cover_count
                                        )),
                                ),
                        )
                        .child(
                            div().flex().items_center().gap(px(6.)).child(
                                ui::btn(
                                    "导出 Markdown",
                                    ui::BtnKind::Secondary,
                                    Some(Icon::FileText),
                                )
                                .on_mouse_down(
                                    gpui::MouseButton::Left,
                                    move |_, _, cx| {
                                        export_this.update(cx, |app, cx| app.export_handout(cx));
                                    },
                                ),
                            ),
                        ),
                )
                .child(
                    ui::panel().flex_1().min_h(px(0.)).p(px(20.)).child(
                        div()
                            .id("handout-preview")
                            .size_full()
                            .overflow_y_scroll()
                            .pr(px(6.))
                            .child(content),
                    ),
                )
                .into_any_element()
        } else {
            ui::panel()
                .flex_1()
                .child(ui::empty_state(
                    Icon::Book,
                    "选择一份讲义",
                    "左侧列表点选即可预览",
                ))
                .into_any_element()
        };

        div()
            .size_full()
            .flex()
            .gap(px(12.))
            .child(left)
            .child(body)
            .into_any_element()
    }
}

fn md_line(line: &str) -> gpui::Div {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return div().h(px(4.));
    }
    if let Some(rest) = trimmed.strip_prefix("### ") {
        return div()
            .pt(px(4.))
            .text_size(px(12.5))
            .font_weight(FontWeight::SEMIBOLD)
            .child(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("## ") {
        return div()
            .pt(px(6.))
            .text_size(px(14.))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme::text_primary())
            .child(rest.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("# ") {
        return div()
            .pb(px(4.))
            .text_size(px(19.))
            .font_weight(FontWeight::BOLD)
            .child(rest.to_string());
    }
    if trimmed.starts_with("{{") && trimmed.ends_with("}}") {
        let name = trimmed.trim_matches(|c| c == '{' || c == '}').to_string();
        return div()
            .my(px(4.))
            .h(px(30.))
            .w_full()
            .rounded(px(8.))
            .border_1()
            .border_dashed()
            .border_color(theme::glass_border())
            .flex()
            .items_center()
            .justify_center()
            .gap(px(6.))
            .text_size(px(10.5))
            .text_color(theme::text_tertiary())
            .child(icon(Icon::Folder, 12., theme::text_tertiary()))
            .child(format!("封面占位 · {name}"));
    }
    if trimmed.starts_with("| ") || trimmed.starts_with('|') {
        if trimmed
            .chars()
            .all(|c| c == '|' || c == '-' || c == ':' || c == ' ')
        {
            return div();
        }
        return div()
            .text_size(px(10.5))
            .text_color(theme::text_secondary())
            .child(trimmed.to_string());
    }
    if let Some(rest) = trimmed.strip_prefix("- ") {
        return div()
            .flex()
            .items_start()
            .gap(px(6.))
            .text_size(px(11.5))
            .line_height(px(19.))
            .text_color(theme::text_secondary())
            .child(div().text_color(theme::accent()).child("•"))
            .child(ui::rich_text(rest));
    }
    if trimmed.starts_with("```") {
        return div().h(px(2.));
    }
    if trimmed
        .chars()
        .next()
        .map(|c| c.is_ascii_digit())
        .unwrap_or(false)
        && trimmed.contains(". ")
    {
        return div()
            .text_size(px(11.5))
            .line_height(px(19.))
            .text_color(theme::text_secondary())
            .child(ui::rich_text(trimmed));
    }
    div()
        .text_size(px(11.5))
        .line_height(px(19.))
        .text_color(theme::text_secondary())
        .child(ui::rich_text(trimmed))
}
