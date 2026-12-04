//! Application shell: state, navigation, sidebar, top bar and the welcome screen.

use std::collections::HashSet;
use std::path::PathBuf;

use gpui::prelude::*;
use gpui::{AnyElement, Context, Div, FontWeight, MouseButton, SharedString, Window, div, px};
use serde::{Deserialize, Serialize};

use crate::components as ui;
use crate::db::Database;
use crate::icons::{Icon, icon};
use crate::models::*;
use crate::text_input::TextInput;
use crate::theme;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Page {
    Home,
    Papers,
    Detail,
    Pick,
    Compose,
    Handouts,
    Settings,
}

#[derive(Clone)]
pub struct DetailState {
    pub paper: Paper,
    pub questions: Vec<Question>,
    pub composed: bool,
}

#[derive(Serialize, Deserialize, Default)]
struct Config {
    db_path: Option<String>,
}

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("OpenExam")
}

fn config_path() -> PathBuf {
    config_dir().join("config.json")
}

fn basket_path() -> PathBuf {
    config_dir().join("basket.json")
}

fn read_config() -> Config {
    std::fs::read_to_string(config_path())
        .ok()
        .and_then(|s| serde_json::from_str(&s).ok())
        .unwrap_or_default()
}

fn write_config(path: &PathBuf) {
    let cfg = Config {
        db_path: Some(path.to_string_lossy().to_string()),
    };
    if let Some(parent) = config_path().parent() {
        std::fs::create_dir_all(parent).ok();
    }
    if let Ok(s) = serde_json::to_string_pretty(&cfg) {
        std::fs::write(config_path(), s).ok();
    }
}

/// 默认库：`<Documents>/OpenExam/openexam.db`，首次启动自动创建。
pub fn default_db_path() -> PathBuf {
    dirs::document_dir()
        .or_else(dirs::home_dir)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("OpenExam")
        .join("openexam.db")
}

pub struct OpenExamApp {
    pub(crate) db: Option<Database>,
    pub(crate) db_path: PathBuf,
    pub(crate) db_error: Option<String>,
    pub(crate) subjects: Vec<SubjectTables>,
    pub(crate) subject_key: String,
    pub(crate) pick_subject: String,
    pub(crate) paper_stage: String,
    pub(crate) qtype: String,
    pub(crate) page: Page,
    pub(crate) papers: Vec<Paper>,
    pub(crate) recent: Vec<Paper>,
    pub(crate) stats: Stats,
    pub(crate) detail: Option<DetailState>,
    pub(crate) bank: Vec<Question>,
    pub(crate) expanded: HashSet<String>,
    pub(crate) basket: Vec<BasketItem>,
    pub(crate) handouts: Vec<Handout>,
    pub(crate) handout_open: Option<Handout>,
    pub(crate) composed: Vec<Paper>,
    pub(crate) search_input: gpui::Entity<TextInput>,
    pub(crate) toast: Option<(String, bool)>,
}

impl OpenExamApp {
    pub fn new(cx: &mut Context<Self>, initial: Option<PathBuf>) -> Self {
        let search_input = cx.new(|cx| TextInput::new(cx, "搜索试卷、地区或题型…"));
        let configured = read_config()
            .db_path
            .map(PathBuf::from)
            .unwrap_or_else(default_db_path);
        let path = initial.unwrap_or(configured);
        // 本地优先：默认库不存在就当场建一份空库，而不是停在“文件没找到”。
        if !path.exists() {
            let _ = Database::create(&path);
        }
        let basket = std::fs::read_to_string(basket_path())
            .ok()
            .and_then(|s| serde_json::from_str::<Vec<BasketItem>>(&s).ok())
            .unwrap_or_default();

        let mut app = Self {
            db: None,
            db_path: path,
            db_error: None,
            subjects: Vec::new(),
            subject_key: String::new(),
            pick_subject: "all".into(),
            paper_stage: "全部".into(),
            qtype: String::new(),
            page: Page::Home,
            papers: Vec::new(),
            recent: Vec::new(),
            stats: Stats::default(),
            detail: None,
            bank: Vec::new(),
            expanded: HashSet::new(),
            basket,
            handouts: Vec::new(),
            handout_open: None,
            composed: Vec::new(),
            search_input: search_input.clone(),
            toast: None,
        };

        cx.observe(&search_input, |this, _, cx| {
            this.refresh_papers(cx);
            this.refresh_bank(cx);
            cx.notify();
        })
        .detach();

        let path = app.db_path.clone();
        app.load_db(path, cx);
        app
    }

    pub fn load_db(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        match Database::open(&path) {
            Ok(db) => {
                self.db = Some(db);
                self.db_path = path.clone();
                self.db_error = None;
                write_config(&path);
                self.reload_all(cx);
            }
            Err(e) => {
                self.db = None;
                self.db_error = Some(e.to_string());
                self.toast = Some((format!("打开题库失败：{e}"), true));
            }
        }
        cx.notify();
    }

    pub fn reload_all(&mut self, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else { return };
        let subjects = db.discover_subjects().unwrap_or_default();
        let stats = db.stats().unwrap_or_default();
        let handouts = db.handouts().unwrap_or_default();
        let composed = db.composed_papers().unwrap_or_default();
        let recent = db.all_papers("", 8).unwrap_or_default();
        self.subjects = subjects;
        self.recent = recent;
        self.stats = stats;
        self.handouts = handouts;
        self.composed = composed;

        if self.subjects.is_empty() {
            // 新建的空库没有学科表，这是正常状态；只有连基础表都没有时才当成选错文件。
            let tables = db.tables().unwrap_or_default();
            let looks_like_library = tables.iter().any(|t| {
                t == "handouts" || t == "papers" || t.starts_with("p_") || t.starts_with("q_")
            });
            if !looks_like_library {
                self.db_error = Some("这个文件看起来不是 OpenExam 题库。".into());
            }
        } else if self.subject_key.is_empty()
            || !self.subjects.iter().any(|s| s.key == self.subject_key)
        {
            self.subject_key = self
                .subjects
                .iter()
                .find(|s| s.key == "gz_wl")
                .or_else(|| self.subjects.first())
                .map(|s| s.key.clone())
                .unwrap_or_default();
        }
        self.refresh_papers(cx);
        self.refresh_bank(cx);
        self.refresh_handouts(cx);
    }

    pub fn refresh_papers(&mut self, cx: &mut Context<Self>) {
        let search = self.search_input.read(cx).content();
        let subject_key = self.subject_key.clone();
        let subjects = self.subjects.clone();
        let Some(db) = self.db.as_ref() else { return };
        if subject_key == "all" {
            self.papers = db.all_papers(&search, 300).unwrap_or_default();
        } else if let Some(s) = subjects.iter().find(|s| s.key == subject_key) {
            self.papers = db.papers(s, &search, 800).unwrap_or_default();
        } else {
            self.papers.clear();
        }
    }

    pub fn refresh_bank(&mut self, cx: &mut Context<Self>) {
        let search = self.search_input.read(cx).content();
        let subject = if self.pick_subject == "all" {
            None
        } else {
            Some(self.pick_subject.clone())
        };
        let qtype = self.qtype.clone();
        let Some(db) = self.db.as_ref() else { return };
        self.bank = db
            .question_bank(subject.as_deref(), &qtype, &search, 300)
            .unwrap_or_default();
    }

    pub fn refresh_handouts(&mut self, _cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else { return };
        self.handouts = db.handouts().unwrap_or_default();
        if self.handout_open.is_none() {
            self.handout_open = self
                .handouts
                .first()
                .and_then(|h| db.handout(&h.id).ok().flatten());
        }
    }

    pub fn refresh_composed(&mut self, _cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else { return };
        self.composed = db.composed_papers().unwrap_or_default();
    }

    pub fn go(&mut self, page: Page, cx: &mut Context<Self>) {
        self.page = page;
        self.toast = None;
        match page {
            Page::Papers | Page::Home => self.refresh_papers(cx),
            Page::Pick => self.refresh_bank(cx),
            Page::Handouts => self.refresh_handouts(cx),
            Page::Compose => self.refresh_composed(cx),
            _ => {}
        }
        cx.notify();
    }

    pub fn open_paper(&mut self, key: String, id: String, composed: bool, cx: &mut Context<Self>) {
        let Some(db) = self.db.as_ref() else { return };
        let paper = if composed {
            self.composed.iter().find(|p| p.id == id).cloned()
        } else {
            db.paper(&key, &id).ok().flatten()
        };
        let Some(paper) = paper else {
            self.toast = Some(("找不到这份试卷，可能已被删除".into(), true));
            cx.notify();
            return;
        };
        let questions = if composed {
            db.composed_questions(&key, &id)
        } else {
            db.questions(&key, &id)
        }
        .unwrap_or_default();
        self.detail = Some(DetailState {
            paper,
            questions,
            composed,
        });
        self.expanded.clear();
        self.page = Page::Detail;
        self.toast = None;
        cx.notify();
    }

    pub fn toggle_analysis(&mut self, key: String, cx: &mut Context<Self>) {
        if !self.expanded.remove(&key) {
            self.expanded.insert(key);
        }
        cx.notify();
    }

    pub fn add_to_basket(&mut self, q: &Question, cx: &mut Context<Self>) {
        if self.basket.iter().any(|b| {
            b.paper_id == q.paper_id && b.number == q.number && b.subject_key == q.subject_key
        }) {
            self.toast = Some(("这道题已经在试题篮里了".into(), false));
            cx.notify();
            return;
        }
        self.basket.push(BasketItem::from_question(q));
        self.save_basket();
        self.toast = Some((format!("已加入试题篮 · 第 {} 题", self.basket.len()), false));
        cx.notify();
    }

    pub fn remove_basket(&mut self, idx: usize, cx: &mut Context<Self>) {
        if idx < self.basket.len() {
            self.basket.remove(idx);
            self.save_basket();
            cx.notify();
        }
    }

    pub fn clear_basket(&mut self, cx: &mut Context<Self>) {
        self.basket.clear();
        self.save_basket();
        cx.notify();
    }

    fn save_basket(&self) {
        if let Some(parent) = basket_path().parent() {
            std::fs::create_dir_all(parent).ok();
        }
        if let Ok(s) = serde_json::to_string_pretty(&self.basket) {
            std::fs::write(basket_path(), s).ok();
        }
    }

    pub fn compose_from_basket(&mut self, cx: &mut Context<Self>) {
        if self.basket.is_empty() {
            self.toast = Some(("试题篮是空的，先挑几道题".into(), true));
            cx.notify();
            return;
        }
        let Some(db) = self.db.as_mut() else { return };
        let mut groups: std::collections::BTreeMap<String, Vec<BasketItem>> = Default::default();
        for item in &self.basket {
            groups
                .entry(item.subject_key.clone())
                .or_default()
                .push(item.clone());
        }
        let stamp = chrono::Local::now().format("%m-%d %H:%M").to_string();
        let mut made = 0;
        let mut failed = None;
        for (key, items) in &groups {
            let name = subject_def(key).map(|s| s.name).unwrap_or("组卷");
            let title = format!("{stamp} 组卷 · {name}");
            match db.save_composed(key, &title, items) {
                Ok(_) => made += 1,
                Err(e) => failed = Some(e.to_string()),
            }
        }
        if let Some(e) = failed {
            self.toast = Some((format!("组卷失败：{e}"), true));
        } else {
            self.basket.clear();
            self.save_basket();
            self.refresh_composed(cx);
            self.page = Page::Compose;
            self.toast = Some((format!("已生成 {made} 份组卷"), false));
        }
        cx.notify();
    }

    pub fn export_handout(&mut self, cx: &mut Context<Self>) {
        let Some(h) = self.handout_open.clone() else {
            return;
        };
        let dir = self
            .db_path
            .parent()
            .unwrap_or(std::path::Path::new("."))
            .join("exports");
        std::fs::create_dir_all(&dir).ok();
        let safe: String = h
            .title
            .chars()
            .map(|c| {
                if c.is_alphanumeric() || c == '-' || c == '_' {
                    c
                } else {
                    '-'
                }
            })
            .collect();
        let path = dir.join(format!("{safe}.md"));
        match std::fs::write(&path, format!("# {}\n\n{}", h.title, h.content)) {
            Ok(_) => {
                self.toast = Some((format!("已导出到 {}", path.display()), false));
                cx.open_with_system(&path);
            }
            Err(e) => self.toast = Some((format!("导出失败：{e}"), true)),
        }
        cx.notify();
    }
}

impl Render for OpenExamApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if self.db.is_none() {
            return self.render_welcome(window, cx);
        }
        let content = match self.page {
            Page::Home => self.render_home(window, cx),
            Page::Papers => self.render_papers(window, cx),
            Page::Detail => self.render_detail(window, cx),
            Page::Pick => self.render_pick(window, cx),
            Page::Compose => self.render_compose(window, cx),
            Page::Handouts => self.render_handouts(window, cx),
            Page::Settings => self.render_settings(window, cx),
        };

        let sidebar = self.render_sidebar(window, cx);
        let topbar = self.render_topbar(window, cx);

        let main = div()
            .flex_1()
            .h_full()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .child(topbar)
            .child(
                div()
                    .flex_1()
                    .min_h(px(0.))
                    .px(px(24.))
                    .pb(px(18.))
                    .child(content),
            );

        let mut shell = div()
            .relative()
            .size_full()
            .bg(theme::wallpaper())
            .font_family(theme::UI_FONT)
            .text_color(theme::text_primary())
            .child(div().absolute().size_full().bg(theme::wallpaper_veil()))
            .child(div().size_full().flex().child(sidebar).child(main));

        if let Some((text, error)) = &self.toast {
            let text = text.clone();
            let is_error = *error;
            shell = shell.child(
                div()
                    .absolute()
                    .left(px(0.))
                    .right(px(0.))
                    .bottom(px(22.))
                    .flex()
                    .justify_center()
                    .child(
                        div()
                            .px(px(14.))
                            .h(px(34.))
                            .rounded(px(17.))
                            .flex()
                            .items_center()
                            .gap(px(7.))
                            .bg(theme::a(0x1B1F2Eee))
                            .border_1()
                            .border_color(if is_error {
                                theme::a(0xFF453A55)
                            } else {
                                theme::glass_border()
                            })
                            .shadow(theme::floating_shadow())
                            .text_size(px(12.))
                            .text_color(if is_error {
                                theme::danger()
                            } else {
                                theme::text_primary()
                            })
                            .child(icon(
                                if is_error { Icon::Info } else { Icon::Check },
                                13.,
                                if is_error {
                                    theme::danger()
                                } else {
                                    theme::success()
                                },
                            ))
                            .child(text),
                    ),
            );
        }
        shell.into_any_element()
    }
}

impl OpenExamApp {
    fn render_sidebar(&self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let mut nav = div().flex().flex_col().gap(px(2.)).px(px(4.));
        for (page, label, icon_kind, count) in [
            (Page::Home, "首页", Icon::Home, None),
            (
                Page::Papers,
                "真题卷",
                Icon::FileText,
                Some(self.stats.papers),
            ),
            (Page::Pick, "选题", Icon::List, None),
            (
                Page::Compose,
                "我的组卷",
                Icon::Layers,
                Some(self.composed.len()),
            ),
            (
                Page::Handouts,
                "讲义",
                Icon::Book,
                Some(self.stats.handouts),
            ),
        ] {
            nav = nav.child(self.nav_item(page, label, icon_kind, count, cx));
        }

        let paper_count = self.stats.questions;
        div()
            .w(px(214.))
            .h_full()
            .flex_shrink_0()
            .flex()
            .flex_col()
            .py(px(16.))
            .px(px(12.))
            .bg(theme::a(0xFFFFFF09))
            .border_r_1()
            .border_color(theme::a(0xFFFFFF10))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(9.))
                    .px(px(8.))
                    .pb(px(18.))
                    .child(
                        div()
                            .size(px(30.))
                            .rounded(px(9.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .bg(theme::grad(140., 0x3A9BFFff, 0x6C5CE7ff))
                            .shadow(theme::panel_shadow())
                            .text_size(px(15.))
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme::a(0xFFFFFFff))
                            .child("L"),
                    )
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(1.))
                            .child(
                                div()
                                    .text_size(px(13.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child("OpenExamApp"),
                            )
                            .child(
                                div()
                                    .text_size(px(9.5))
                                    .text_color(theme::text_tertiary())
                                    .child("Rust · GPUI"),
                            ),
                    ),
            )
            .child(nav)
            .child(div().flex_1())
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .p(px(10.))
                    .rounded(px(10.))
                    .bg(theme::a(0x00000026))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_size(px(10.))
                                    .text_color(theme::text_tertiary())
                                    .child("本地题库"),
                            )
                            .child(icon(Icon::Folder, 11., theme::text_tertiary())),
                    )
                    .child(
                        div()
                            .text_size(px(11.))
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme::text_secondary())
                            .child(
                                self.db_path
                                    .file_name()
                                    .map(|s| s.to_string_lossy().to_string())
                                    .unwrap_or_else(|| "openexam.db".into()),
                            ),
                    )
                    .child(
                        div()
                            .text_size(px(10.))
                            .text_color(theme::text_tertiary())
                            .child(format!(
                                "{} 份试卷 · {} 道题",
                                self.stats.papers, paper_count
                            )),
                    ),
            )
            .child(div().h(px(6.)))
            .child(self.nav_item(Page::Settings, "设置", Icon::Gear, None, cx))
            .into_any_element()
    }

    fn nav_item(
        &self,
        page: Page,
        label: &'static str,
        icon_kind: Icon,
        count: Option<usize>,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let active = self.page == page;
        let fg = if active {
            theme::text_primary()
        } else {
            theme::text_secondary()
        };
        let this = cx.entity();
        let mut row = div()
            .id(SharedString::from(format!("nav-{label}")))
            .h(px(34.))
            .px(px(10.))
            .rounded(px(8.))
            .flex()
            .items_center()
            .gap(px(9.))
            .cursor_pointer()
            .text_size(px(12.5))
            .text_color(fg)
            .child(icon(
                icon_kind,
                15.,
                if active {
                    theme::accent()
                } else {
                    theme::text_tertiary()
                },
            ))
            .child(div().flex_1().child(label))
            .on_mouse_down(gpui::MouseButton::Left, move |_, _, cx| {
                this.update(cx, |app, cx| app.go(page, cx));
            });
        if active {
            row = row
                .bg(theme::accent_soft(0x24))
                .font_weight(FontWeight::MEDIUM);
        } else {
            row = row.hover(|s| s.bg(theme::glass_hover()));
        }
        if let Some(c) = count {
            if c > 0 {
                row = row.child(
                    div()
                        .text_size(px(9.5))
                        .text_color(if active {
                            theme::accent()
                        } else {
                            theme::text_tertiary()
                        })
                        .child(format!("{c}")),
                );
            }
        }
        row
    }

    fn render_topbar(&self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let (title, subtitle): (&'static str, String) = match self.page {
            Page::Home => ("概览", "本地题库 · 今天也在积累".into()),
            Page::Papers => (
                "真题卷",
                format!("{} 份试卷 · {}", self.papers.len(), self.subject_label()),
            ),
            Page::Detail => (
                "试卷详情",
                self.detail
                    .as_ref()
                    .map(|d| format!("{} · {} 题", d.paper.subject_name, d.questions.len()))
                    .unwrap_or_default(),
            ),
            Page::Pick => ("选题", format!("{} 道题可挑", self.bank.len())),
            Page::Compose => ("我的组卷", format!("{} 份组卷", self.composed.len())),
            Page::Handouts => ("讲义", format!("{} 份讲义", self.handouts.len())),
            Page::Settings => ("设置", "题库位置 · 数据 · 快捷键".into()),
        };

        let show_search = matches!(self.page, Page::Papers | Page::Pick);
        let mut right = div().flex().items_center().gap(px(8.));
        if show_search {
            right = right.child(ui::search_box(self.search_input.clone(), 236., cx));
        }
        let this = cx.entity();
        right = right.child(div().flex().items_center().gap(px(2.)).child(
            ui::icon_btn(Icon::Clock, "刷新").on_mouse_down(
                gpui::MouseButton::Left,
                move |_, _, cx| {
                    this.update(cx, |app, cx| app.reload_all(cx));
                },
            ),
        ));

        div()
            .h(px(70.))
            .flex_shrink_0()
            .px(px(24.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.))
                    .on_mouse_down(MouseButton::Left, |_, window, _| window.start_window_move())
                    .child(
                        div()
                            .text_size(px(19.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(title),
                    )
                    .child(
                        div()
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child(subtitle),
                    ),
            )
            .child(right)
            .into_any_element()
    }

    pub fn subject_label(&self) -> String {
        if self.subject_key == "all" {
            "全部学科".into()
        } else {
            self.subjects
                .iter()
                .find(|s| s.key == self.subject_key)
                .map(|s| s.name.clone())
                .unwrap_or_else(|| "全部学科".into())
        }
    }

    fn render_welcome(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let this = cx.entity();
        let this2 = this.clone();
        let error = self.db_error.clone();
        let path_text = self.db_path.display().to_string();
        let has_file = self.db_path.exists();

        div()
            .size_full()
            .bg(theme::wallpaper())
            .font_family(theme::UI_FONT)
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(470.))
                    .p(px(30.))
                    .rounded(px(22.))
                    .bg(theme::a(0xFFFFFF12))
                    .border_1()
                    .border_color(theme::glass_border())
                    .shadow(theme::floating_shadow())
                    .flex()
                    .flex_col()
                    .gap(px(14.))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(px(12.))
                            .child(
                                div()
                                    .size(px(44.))
                                    .rounded(px(13.))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .bg(theme::grad(140., 0x3A9BFFff, 0x6C5CE7ff))
                                    .text_size(px(20.))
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
                                            .text_size(px(17.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("OpenExam"),
                                    )
                                    .child(
                                        div()
                                            .text_size(px(10.5))
                                            .text_color(theme::text_tertiary())
                                            .child("Rust + GPUI · 本地 SQLite，开箱即建库"),
                                    ),
                            ),
                    )
                    .child(div().h(px(1.)).w_full().bg(theme::divider()))
                    .child(
                        div()
                            .text_size(px(12.))
                            .line_height(px(20.))
                            .text_color(theme::text_secondary())
                            .child("题库没打开。可以新建一份示例题库熟悉界面，也可以打开已有的 .db（含网页版 LeinExam 的库）。"),
                    )
                    .child(
                        div()
                            .p(px(10.))
                            .rounded(px(8.))
                            .bg(theme::a(0x00000033))
                            .border_1()
                            .border_color(theme::glass_border_soft())
                            .text_size(px(10.5))
                            .text_color(theme::text_tertiary())
                            .child(path_text),
                    )
                    .when_some(error, |d, err| {
                        d.child(
                            div()
                                .p(px(9.))
                                .rounded(px(8.))
                                .bg(theme::a(0xFF453A14))
                                .text_size(px(11.))
                                .text_color(theme::danger())
                                .child(err),
                        )
                    })
                    .child(
                        div()
                            .flex()
                            .gap(px(8.))
                            .justify_end()
                            .child(
                                ui::btn("打开题库…", ui::BtnKind::Secondary, Some(Icon::Folder))
                                    .on_mouse_down(gpui::MouseButton::Left, move |_, window, cx| {
                                        let rx = cx.prompt_for_paths(gpui::PathPromptOptions {
                                            files: true,
                                            directories: false,
                                            multiple: false,
                                            prompt: Some("选择题库 .db".into()),
                                        });
                                        let this = this.clone();
                                        window
                                            .spawn(cx, async move |cx: &mut gpui::AsyncWindowContext| {
                                                if let Ok(Ok(Some(paths))) = rx.await {
                                                    if let Some(path) = paths.into_iter().next() {
                                                        this.update(cx, |app, cx| {
                                                            app.load_db(path, cx);
                                                        })
                                                        .ok();
                                                    }
                                                }
                                            })
                                            .detach();
                                    }),
                            )
                            .child(ui::btn("创建示例题库", ui::BtnKind::Primary, Some(Icon::Sparkle)).on_mouse_down(gpui::MouseButton::Left, 
                                move |_, window, cx| {
                                    let this = this2.clone();
                                    let path = config_dir().join("示例题库").join("openexam.db");
                                    window
                                        .spawn(cx, async move |cx: &mut gpui::AsyncWindowContext| {
                                            let result = crate::seed::seed(&path);
                                            this.update(cx, |app, cx| match result {
                                                Ok(_) => app.load_db(path, cx),
                                                Err(e) if path.exists() => {
                                                    // 示例库已经生成过，直接打开，不重复报错
                                                    let _ = e;
                                                    app.load_db(path, cx);
                                                }
                                                Err(e) => {
                                                    app.toast = Some((e.to_string(), true));
                                                    cx.notify();
                                                }
                                            })
                                            .ok();
                                        })
                                        .detach();
                                },
                            )),
                    )
                    .when(has_file, |d| {
                        d.child(div().text_size(px(10.)).text_color(theme::text_tertiary()).child("文件存在但无法读取？试试在设置里重新选择。"))
                    }),
            )
            .into_any_element()
    }
}
