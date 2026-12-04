//! Domain model shared by the SQLite layer and the views.
//!
//! The web app builds its schema at runtime (tables `p_<subject>` / `q_<subject>`),
//! so every record here is the *narrowed* view of a dynamic row: missing columns
//! fall back to empty values instead of failing the query.

use serde::{Deserialize, Serialize};

pub type Row = serde_json::Map<String, serde_json::Value>;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SubjectDef {
    pub key: &'static str,
    pub name: &'static str,
    pub stage: &'static str,
    pub subject: &'static str,
}

pub const SUBJECTS: &[SubjectDef] = &[
    SubjectDef {
        key: "xx_yw",
        name: "小学语文",
        stage: "小学",
        subject: "语文",
    },
    SubjectDef {
        key: "xx_sx",
        name: "小学数学",
        stage: "小学",
        subject: "数学",
    },
    SubjectDef {
        key: "xx_yy",
        name: "小学英语",
        stage: "小学",
        subject: "英语",
    },
    SubjectDef {
        key: "cz_yw",
        name: "初中语文",
        stage: "初中",
        subject: "语文",
    },
    SubjectDef {
        key: "cz_sx",
        name: "初中数学",
        stage: "初中",
        subject: "数学",
    },
    SubjectDef {
        key: "cz_yy",
        name: "初中英语",
        stage: "初中",
        subject: "英语",
    },
    SubjectDef {
        key: "cz_wl",
        name: "初中物理",
        stage: "初中",
        subject: "物理",
    },
    SubjectDef {
        key: "cz_hx",
        name: "初中化学",
        stage: "初中",
        subject: "化学",
    },
    SubjectDef {
        key: "cz_sw",
        name: "初中生物",
        stage: "初中",
        subject: "生物",
    },
    SubjectDef {
        key: "cz_ddyff",
        name: "初中道德与法治",
        stage: "初中",
        subject: "道德与法治",
    },
    SubjectDef {
        key: "cz_ls",
        name: "初中历史",
        stage: "初中",
        subject: "历史",
    },
    SubjectDef {
        key: "cz_dl",
        name: "初中地理",
        stage: "初中",
        subject: "地理",
    },
    SubjectDef {
        key: "cz_kx",
        name: "初中科学",
        stage: "初中",
        subject: "科学",
    },
    SubjectDef {
        key: "gz_yw",
        name: "高中语文",
        stage: "高中",
        subject: "语文",
    },
    SubjectDef {
        key: "gz_sx",
        name: "高中数学",
        stage: "高中",
        subject: "数学",
    },
    SubjectDef {
        key: "gz_yy",
        name: "高中英语",
        stage: "高中",
        subject: "英语",
    },
    SubjectDef {
        key: "gz_zz",
        name: "高中政治",
        stage: "高中",
        subject: "政治",
    },
    SubjectDef {
        key: "gz_ls",
        name: "高中历史",
        stage: "高中",
        subject: "历史",
    },
    SubjectDef {
        key: "gz_dl",
        name: "高中地理",
        stage: "高中",
        subject: "地理",
    },
    SubjectDef {
        key: "gz_wl",
        name: "高中物理",
        stage: "高中",
        subject: "物理",
    },
    SubjectDef {
        key: "gz_hx",
        name: "高中化学",
        stage: "高中",
        subject: "化学",
    },
    SubjectDef {
        key: "gz_sw",
        name: "高中生物",
        stage: "高中",
        subject: "生物",
    },
];

pub fn subject_def(key: &str) -> Option<&'static SubjectDef> {
    SUBJECTS.iter().find(|s| s.key == key)
}

/// Tables that belong to one subject (mirrors `SUBJ_TABLES` in the web app).
#[derive(Clone, Debug)]
pub struct SubjectTables {
    pub key: String,
    pub name: String,
    pub stage: String,
    pub subject: String,
    pub paper_table: String,
    pub question_table: String,
    pub composed_paper_table: String,
    pub composed_question_table: String,
}

#[derive(Clone, Debug, Default)]
pub struct Paper {
    pub id: String,
    pub title: String,
    pub year: Option<i64>,
    pub region: String,
    pub exam_type: String,
    pub grade: String,
    pub subject_key: String,
    pub subject_name: String,
    pub created_at: String,
    pub updated_at: String,
    pub question_count: usize,
    pub total_score: f64,
}

impl Paper {
    pub fn meta_line(&self) -> String {
        let mut parts = Vec::new();
        if let Some(y) = self.year {
            parts.push(format!("{} 年", y));
        }
        if !self.region.is_empty() {
            parts.push(self.region.clone());
        }
        if !self.exam_type.is_empty() {
            parts.push(self.exam_type.clone());
        }
        parts.join(" · ")
    }
}

#[derive(Clone, Debug, Default)]
pub struct Question {
    pub paper_id: String,
    pub number: i64,
    pub qtype: String,
    pub stem: String,
    pub options: Vec<String>,
    pub analysis: String,
    pub score: f64,
    pub difficulty: Option<f64>,
    pub chapter: String,
    pub points: Vec<String>,
    pub subject_key: String,
    pub paper_title: String,
    pub updated_at: String,
}

impl Question {
    pub fn qtype_label(&self) -> &'static str {
        match self.qtype.as_str() {
            "choice" => "选择题",
            "fill" => "填空题",
            "solve" => "解答题",
            _ => "题目",
        }
    }

    pub fn key(&self) -> String {
        format!("{}#{}", self.paper_id, self.number)
    }
}

#[derive(Clone, Debug, Default)]
pub struct Handout {
    pub id: String,
    pub title: String,
    pub content: String,
    pub cover_count: i64,
    pub subject: String,
    pub updated_at: String,
}

#[derive(Clone, Debug, Default)]
pub struct SubjectStat {
    pub key: String,
    pub name: String,
    pub papers: usize,
    pub questions: usize,
}

#[derive(Clone, Debug, Default)]
pub struct Stats {
    pub papers: usize,
    pub questions: usize,
    pub subjects: usize,
    pub handouts: usize,
    pub chars: usize,
    pub per_subject: Vec<SubjectStat>,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
pub struct BasketItem {
    pub paper_id: String,
    pub number: i64,
    pub subject_key: String,
    pub subject_name: String,
    pub paper_title: String,
    pub stem: String,
    pub qtype: String,
    pub score: f64,
    pub options: Vec<String>,
}

impl BasketItem {
    pub fn from_question(q: &Question) -> Self {
        Self {
            paper_id: q.paper_id.clone(),
            number: q.number,
            subject_key: q.subject_key.clone(),
            subject_name: subject_def(&q.subject_key)
                .map(|s| s.name.to_string())
                .unwrap_or_default(),
            paper_title: q.paper_title.clone(),
            stem: q.stem.clone(),
            qtype: q.qtype.clone(),
            score: q.score,
            options: q.options.clone(),
        }
    }
}

/// Extract a string from a dynamic SQLite row (numbers, arrays and JSON arrays included).
pub fn row_str(row: &Row, key: &str) -> String {
    match row.get(key) {
        Some(serde_json::Value::String(s)) => s.clone(),
        Some(serde_json::Value::Number(n)) => n.to_string(),
        Some(serde_json::Value::Array(items)) => items
            .iter()
            .map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .collect::<Vec<_>>()
            .join("、"),
        Some(serde_json::Value::Bool(b)) => b.to_string(),
        _ => String::new(),
    }
}

pub fn row_i64(row: &Row, key: &str) -> Option<i64> {
    match row.get(key) {
        Some(serde_json::Value::Number(n)) => n.as_i64().or_else(|| n.as_f64().map(|f| f as i64)),
        Some(serde_json::Value::String(s)) => s.trim().parse().ok(),
        _ => None,
    }
}

pub fn row_f64(row: &Row, key: &str) -> Option<f64> {
    match row.get(key) {
        Some(serde_json::Value::Number(n)) => n.as_f64(),
        Some(serde_json::Value::String(s)) => s.trim().parse().ok(),
        _ => None,
    }
}

/// `options` / `points` can be a JSON array or a newline / 顿号 separated list.
pub fn row_list(row: &Row, key: &str) -> Vec<String> {
    let Some(value) = row.get(key) else {
        return Vec::new();
    };
    match value {
        serde_json::Value::Array(items) => items
            .iter()
            .map(|v| match v {
                serde_json::Value::String(s) => s.clone(),
                other => other.to_string(),
            })
            .filter(|s| !s.trim().is_empty())
            .collect(),
        serde_json::Value::String(s) => {
            let t = s.trim();
            if t.is_empty() {
                return Vec::new();
            }
            if t.starts_with('[') {
                if let Ok(serde_json::Value::Array(items)) =
                    serde_json::from_str::<serde_json::Value>(t)
                {
                    return items
                        .iter()
                        .map(|v| {
                            v.as_str()
                                .map(str::to_string)
                                .unwrap_or_else(|| v.to_string())
                        })
                        .collect();
                }
            }
            t.split(['\n', '、'])
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_string)
                .collect()
        }
        _ => Vec::new(),
    }
}
