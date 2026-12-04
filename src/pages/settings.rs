//! 设置：题库位置、数据概览、快捷键与关于。

use gpui::prelude::*;
use gpui::{AnyElement, Context, FontWeight, Window, div, px};

use crate::app::OpenExamApp;
use crate::components as ui;
use crate::icons::{Icon, icon};
use crate::theme;

impl OpenExamApp {
    pub(crate) fn render_settings(
        &mut self,
        _window: &mut Window,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let this = cx.entity();
        let path_text = self.db_path.display().to_string();
        let stats = self.stats.clone();

        let open_this = this.clone();
        let reveal_this = this.clone();
        let reload_this = this.clone();
        let seed_this = this.clone();

        let db_card = ui::panel()
            .p(px(16.))
            .flex()
            .flex_col()
            .gap(px(10.))
            .child(ui::section_title("题库位置", Some("SQLite 文件".into()), None))
            .child(
                div()
                    .p(px(10.))
                    .rounded(px(8.))
                    .bg(theme::a(0x0000002E))
                    .border_1()
                    .border_color(theme::glass_border_soft())
                    .text_size(px(10.5))
                    .line_height(px(17.))
                    .text_color(theme::text_secondary())
                    .child(path_text),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(7.))
                    .flex_wrap()
                    .child(
                        ui::btn("打开题库…", ui::BtnKind::Primary, Some(Icon::Folder)).on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                            let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
                                files: true,
                                directories: false,
                                multiple: false,
                                prompt: Some("选择题库 .db".into()),
                            });
                            let this = open_this.clone();
                            window
                                .spawn(cx, async move |cx: &mut gpui::AsyncWindowContext| {
                                    if let Ok(Ok(Some(paths))) = rx.await {
                                        if let Some(path) = paths.into_iter().next() {
                                            this.update(cx, |app, cx| app.load_db(path, cx)).ok();
                                        }
                                    }
                                })
                                .detach();
                        }),
                    )
                    .child(
                        ui::btn("在文件管理器中显示", ui::BtnKind::Secondary, Some(Icon::Info)).on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                            let path = reveal_this.read(cx).db_path.clone();
                            cx.reveal_path(&path);
                        }),
                    )
                    .child(
                        ui::btn("重新加载", ui::BtnKind::Ghost, Some(Icon::Clock)).on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                            reload_this.update(cx, |app, cx| app.reload_all(cx));
                        }),
                    ),
            )
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(theme::text_tertiary())
                    .child("OpenExam 自己建库、自己存数据；想接网页版的旧库，点「打开题库…」选那份 .db 即可，格式完全兼容。"),
            );

        let mut rows = div().flex().flex_col();
        for s in stats.per_subject.iter().take(8) {
            rows = rows.child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .py(px(5.))
                    .border_b_1()
                    .border_color(theme::divider())
                    .text_size(px(11.))
                    .child(
                        div()
                            .flex_1()
                            .text_color(theme::text_secondary())
                            .child(s.name.clone()),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex()
                            .justify_end()
                            .text_color(theme::text_tertiary())
                            .child(format!("{} 卷", s.papers)),
                    )
                    .child(
                        div()
                            .w(px(64.))
                            .flex()
                            .justify_end()
                            .text_color(theme::text_primary())
                            .child(format!("{} 题", s.questions)),
                    ),
            );
        }

        let data_card = ui::panel()
            .p(px(16.))
            .flex_1()
            .min_w(px(280.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .child(ui::section_title(
                "数据概览",
                Some(format!("{} 份 · {} 题", stats.papers, stats.questions)),
                None,
            ))
            .child(rows)
            .child(
                div()
                    .text_size(px(10.))
                    .text_color(theme::text_tertiary())
                    .child("只统计已建立试卷表的学科；空表不会出现在这里。"),
            );

        let keys_card = ui::panel()
            .p(px(16.))
            .flex_1()
            .min_w(px(280.))
            .flex()
            .flex_col()
            .gap(px(9.))
            .child(ui::section_title(
                "快捷键",
                Some("搜索框内生效".into()),
                None,
            ))
            .child(key_row("⌘ / Ctrl + A", "全选搜索词"))
            .child(key_row("⌫ / Delete", "删除字符"))
            .child(key_row("← / →", "移动光标，Shift 加选"))
            .child(key_row("⌘ / Ctrl + V", "粘贴"))
            .child(
                div()
                    .pt(px(4.))
                    .text_size(px(10.))
                    .text_color(theme::text_tertiary())
                    .child("窗口内拖动顶栏空白处可移动窗口；滚动列表用触控板或滚轮。"),
            );

        let about = div()
            .flex()
            .items_center()
            .gap(px(10.))
            .p(px(14.))
            .rounded(px(theme::RADIUS_PANEL))
            .bg(theme::a(0xFFFFFF08))
            .border_1()
            .border_color(theme::glass_border_soft())
            .child(
                div()
                    .size(px(32.))
                    .rounded(px(10.))
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(theme::grad(140., 0x3A9BFFff, 0x6C5CE7ff))
                    .text_size(px(14.))
                    .font_weight(FontWeight::BOLD)
                    .child("L"),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .child(
                        div()
                            .text_size(px(11.5))
                            .font_weight(FontWeight::MEDIUM)
                            .child("OpenExam 0.1.0"),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(theme::text_tertiary())
                            .child("Rust · GPUI · SQLite（rusqlite bundled） · 本地优先，不经过业务服务器"),
                    ),
            );

        let seed_path = crate::app::config_dir()
            .join("示例题库")
            .join("openexam.db");
        let seed_btn = ui::btn("生成示例题库", ui::BtnKind::Secondary, Some(Icon::Sparkle))
            .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                let this = seed_this.clone();
                let path = seed_path.clone();
                window
                    .spawn(cx, async move |cx: &mut gpui::AsyncWindowContext| {
                        let result = crate::seed::seed(&path);
                        this.update(cx, |app, cx| match result {
                            Ok(_) => app.load_db(path.clone(), cx),
                            Err(e) => {
                                app.toast = Some((e.to_string(), true));
                                cx.notify();
                            }
                        })
                        .ok();
                    })
                    .detach();
            });

        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .gap(px(12.))
            .pr(px(4.))
            .child(db_card)
            .child(div().flex().gap(px(12.)).items_start().child(data_card).child(keys_card))
            .child(
                div()
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(about)
                    .child(div().flex().items_center().gap(px(6.)).child(seed_btn)),
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(6.))
                    .text_size(px(9.5))
                    .text_color(theme::text_tertiary())
                    .child(icon(Icon::Info, 11., theme::text_tertiary()))
                    .child("这一版覆盖浏览 / 选题 / 组卷 / 讲义预览；录题、云同步、PDF 导出按 docs/ARCHITECTURE.md 的阶段表推进。"),
            )
            .into_any_element()
    }
}

fn key_row(keys: &'static str, what: &'static str) -> gpui::Div {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .child(
            div()
                .h(px(20.))
                .px(px(7.))
                .rounded(px(5.))
                .bg(theme::a(0xFFFFFF14))
                .border_1()
                .border_color(theme::glass_border_soft())
                .flex()
                .items_center()
                .text_size(px(9.5))
                .text_color(theme::text_secondary())
                .child(keys),
        )
        .child(
            div()
                .text_size(px(10.5))
                .text_color(theme::text_tertiary())
                .child(what),
        )
}
