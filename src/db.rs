//! SQLite access layer.
//!
//! A library is a standalone SQLite file this app creates on first launch. The
//! on-disk format is *identical* to the LeinExam web app (sharded
//! `p_<subject>` / `q_<subject>` tables, columns created on demand), so you can
//! also open an existing `leinexam.db` without a migration step. Reads tolerate
//! missing columns; writes create the table/column set they need.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use rusqlite::types::ValueRef;
use rusqlite::{Connection, params};
use serde_json::{Value, json};

use crate::models::*;

pub struct Database {
    pub path: PathBuf,
    conn: Connection,
    col_cache: std::cell::RefCell<HashMap<String, Vec<String>>>,
}

/// Only `[a-z0-9_]` table identifiers are ever interpolated into SQL.
fn ident(raw: &str) -> Result<String> {
    if raw
        .chars()
        .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_')
        && !raw.is_empty()
    {
        Ok(format!("\"{}\"", raw))
    } else {
        anyhow::bail!("bad identifier: {raw}")
    }
}

fn now() -> String {
    chrono::Utc::now()
        .format("%Y-%m-%dT%H:%M:%S%.3fZ")
        .to_string()
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        let conn =
            Connection::open(&path).with_context(|| format!("打开题库失败：{}", path.display()))?;
        conn.execute_batch("PRAGMA journal_mode=DELETE; PRAGMA synchronous=NORMAL;")
            .context("初始化 SQLite 失败")?;
        Ok(Self {
            path,
            conn,
            col_cache: Default::default(),
        })
    }

    /// 新建一份空题库。只建基础表，学科表（`p_*` / `q_*`）在第一次写入时按需创建，
    /// 与网页版的建表方式保持一致。
    pub fn create(path: impl AsRef<Path>) -> Result<Self> {
        let db = Self::open(path)?;
        db.conn.execute_batch(
            "CREATE TABLE IF NOT EXISTS \"handouts\" (\
             \"id\" TEXT PRIMARY KEY, \"title\" TEXT, \"content\" TEXT, \"cover_count\" INTEGER,\
             \"subject\" TEXT, \"owner_id\" TEXT, \"owner_name\" TEXT, \"updated_at\" TEXT);",
        )?;
        Ok(db)
    }

    pub fn tables(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT name FROM sqlite_master WHERE type='table' ORDER BY name")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn has_table(&self, table: &str) -> bool {
        self.table_exists(table).unwrap_or(false)
    }

    fn table_exists(&self, table: &str) -> Result<bool> {
        let mut stmt = self
            .conn
            .prepare("SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1 LIMIT 1")?;
        Ok(stmt.exists(params![table])?)
    }

    pub fn columns(&self, table: &str) -> Vec<String> {
        if let Some(hit) = self.col_cache.borrow().get(table) {
            return hit.clone();
        }
        let Ok(quoted) = ident(table) else {
            return Vec::new();
        };
        let sql = format!("PRAGMA table_info({quoted})");
        let mut out = Vec::new();
        if let Ok(mut stmt) = self.conn.prepare(&sql) {
            if let Ok(rows) = stmt.query_map([], |r| r.get::<_, String>(1)) {
                out = rows.flatten().collect();
            }
        }
        self.col_cache
            .borrow_mut()
            .insert(table.to_string(), out.clone());
        out
    }

    fn has_col(&self, table: &str, col: &str) -> bool {
        self.columns(table).iter().any(|c| c == col)
    }

    fn col_expr(&self, table: &str, col: &str, fallback: &str) -> String {
        if self.has_col(table, col) {
            format!("\"{col}\"")
        } else {
            fallback.to_string()
        }
    }

    fn query_rows(&self, sql: &str, params: &[&dyn rusqlite::ToSql]) -> Result<Vec<Row>> {
        let mut stmt = self.conn.prepare(sql)?;
        let names: Vec<String> = stmt.column_names().iter().map(|s| s.to_string()).collect();
        let mut rows = stmt.query(params)?;
        let mut out = Vec::new();
        while let Some(row) = rows.next()? {
            let mut map = Row::new();
            for (i, name) in names.iter().enumerate() {
                let value = match row.get_ref(i)? {
                    ValueRef::Null => Value::Null,
                    ValueRef::Integer(v) => json!(v),
                    ValueRef::Real(v) => json!(v),
                    ValueRef::Text(v) => json!(String::from_utf8_lossy(v).to_string()),
                    ValueRef::Blob(v) => json!(format!("<blob {} bytes>", v.len())),
                };
                map.insert(name.clone(), value);
            }
            out.push(map);
        }
        Ok(out)
    }

    fn count(&self, table: &str) -> usize {
        let Ok(q) = ident(table) else { return 0 };
        self.conn
            .query_row(&format!("SELECT COUNT(*) FROM {q}"), [], |r| {
                r.get::<_, i64>(0)
            })
            .unwrap_or(0) as usize
    }

    /// Discover sharded tables, in `SUBJECTS` order, plus the legacy single-table layout.
    pub fn discover_subjects(&self) -> Result<Vec<SubjectTables>> {
        let tables = self.tables()?;
        let existing: HashSet<&str> = tables.iter().map(String::as_str).collect();
        let mut out = Vec::new();

        if existing.contains("papers") && existing.contains("questions") {
            out.push(SubjectTables {
                key: String::new(),
                name: "综合题库".into(),
                stage: String::new(),
                subject: String::new(),
                paper_table: "papers".into(),
                question_table: "questions".into(),
                composed_paper_table: "composed_papers".into(),
                composed_question_table: "composed_questions".into(),
            });
        }

        for def in SUBJECTS {
            let p = format!("p_{}", def.key);
            if !existing.contains(p.as_str()) {
                continue;
            }
            let q = format!("q_{}", def.key);
            out.push(SubjectTables {
                key: def.key.to_string(),
                name: def.name.to_string(),
                stage: def.stage.to_string(),
                subject: def.subject.to_string(),
                paper_table: p,
                question_table: if existing.contains(q.as_str()) {
                    q
                } else {
                    String::new()
                },
                composed_paper_table: format!("cp_{}", def.key),
                composed_question_table: format!("cq_{}", def.key),
            });
        }
        Ok(out)
    }

    pub fn subject_tables(&self, key: &str) -> Option<SubjectTables> {
        self.discover_subjects()
            .ok()?
            .into_iter()
            .find(|s| s.key == key)
    }

    fn paper_select(&self, table: &str) -> String {
        let t = ident(table).unwrap();
        let fields = [
            ("id", "''"),
            ("title", "''"),
            ("year", "NULL"),
            ("region", "''"),
            ("exam_type", "''"),
            ("grade", "''"),
            ("created_at", "''"),
            ("updated_at", "''"),
        ];
        let list = fields
            .iter()
            .map(|(c, f)| format!("{} AS {c}", self.col_expr(table, c, f)))
            .collect::<Vec<_>>()
            .join(", ");
        let order = if self.has_col(table, "updated_at") {
            "ORDER BY \"updated_at\" DESC, \"created_at\" DESC"
        } else if self.has_col(table, "created_at") {
            "ORDER BY \"created_at\" DESC"
        } else {
            ""
        };
        format!("SELECT {list} FROM {t} {order}")
    }

    pub fn papers(
        &self,
        subject: &SubjectTables,
        search: &str,
        limit: usize,
    ) -> Result<Vec<Paper>> {
        let base = self.paper_select(&subject.paper_table);
        let mut sql = base;
        let mut bound: Vec<String> = Vec::new();
        if !search.trim().is_empty() {
            let mut clauses = Vec::new();
            for (i, col) in ["title", "region", "exam_type"].iter().enumerate() {
                if self.has_col(&subject.paper_table, col) {
                    clauses.push(format!("\"{col}\" LIKE ?{}", i + 1));
                    bound.push(format!("%{}%", search.trim()));
                }
            }
            if !clauses.is_empty() {
                // Append WHERE before ORDER BY.
                if let Some(pos) = sql.rfind(" ORDER BY ") {
                    sql.insert_str(pos, &format!(" WHERE {}", clauses.join(" OR ")));
                } else {
                    sql.push_str(&format!(" WHERE {}", clauses.join(" OR ")));
                }
            }
        }
        sql.push_str(&format!(" LIMIT {limit}"));
        let params: Vec<&dyn rusqlite::ToSql> =
            bound.iter().map(|s| s as &dyn rusqlite::ToSql).collect();
        let rows = self.query_rows(&sql, &params)?;
        let counts = self.question_counts(subject);
        Ok(rows
            .iter()
            .map(|r| self.paper_from_row(r, subject, counts.get(&row_str(r, "id")).copied()))
            .collect())
    }

    fn question_counts(&self, subject: &SubjectTables) -> HashMap<String, (usize, f64)> {
        let mut map = HashMap::new();
        if subject.question_table.is_empty() {
            return map;
        }
        let Ok(q) = ident(&subject.question_table) else {
            return map;
        };
        let score = self.col_expr(&subject.question_table, "score", "0");
        let sql = format!(
            "SELECT \"paper_id\", COUNT(*) AS c, COALESCE(SUM({score}),0) AS s FROM {q} GROUP BY \"paper_id\""
        );
        if let Ok(rows) = self.query_rows(&sql, &[]) {
            for r in rows {
                let c = row_i64(&r, "c").unwrap_or(0) as usize;
                let s = row_f64(&r, "s").unwrap_or(0.0);
                map.insert(row_str(&r, "paper_id"), (c, s));
            }
        }
        map
    }

    fn paper_from_row(
        &self,
        r: &Row,
        subject: &SubjectTables,
        counts: Option<(usize, f64)>,
    ) -> Paper {
        let (count, score) = counts.unwrap_or((0, 0.0));
        Paper {
            id: row_str(r, "id"),
            title: row_str(r, "title"),
            year: row_i64(r, "year"),
            region: row_str(r, "region"),
            exam_type: row_str(r, "exam_type"),
            grade: row_str(r, "grade"),
            subject_key: subject.key.clone(),
            subject_name: subject.name.clone(),
            created_at: row_str(r, "created_at"),
            updated_at: row_str(r, "updated_at"),
            question_count: count,
            total_score: score,
        }
    }

    pub fn all_papers(&self, search: &str, per_subject_limit: usize) -> Result<Vec<Paper>> {
        let mut all = Vec::new();
        for s in self.discover_subjects()? {
            all.extend(self.papers(&s, search, per_subject_limit)?);
        }
        all.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        Ok(all)
    }

    pub fn paper(&self, subject_key: &str, paper_id: &str) -> Result<Option<Paper>> {
        let Some(subject) = self.subject_tables(subject_key) else {
            return Ok(None);
        };
        let t = ident(&subject.paper_table)?;
        let id_expr = self.col_expr(&subject.paper_table, "id", "''");
        let sql = format!("SELECT * FROM {t} WHERE {id_expr} = ?1 LIMIT 1");
        let rows = self.query_rows(&sql, &[&paper_id])?;
        let counts = self.question_counts(&subject);
        Ok(rows.first().map(|r| {
            let c = counts.get(&row_str(r, "id")).copied();
            self.paper_from_row(r, &subject, c)
        }))
    }

    pub fn questions(&self, subject_key: &str, paper_id: &str) -> Result<Vec<Question>> {
        let Some(subject) = self.subject_tables(subject_key) else {
            return Ok(Vec::new());
        };
        if subject.question_table.is_empty() {
            return Ok(Vec::new());
        }
        let t = ident(&subject.question_table)?;
        let fields = [
            ("number", "0"),
            ("qtype", "''"),
            ("stem", "''"),
            ("options", "''"),
            ("analysis", "''"),
            ("score", "0"),
            ("difficulty", "NULL"),
            ("chapter", "''"),
            ("points", "''"),
            ("updated_at", "''"),
        ];
        let list = fields
            .iter()
            .map(|(c, f)| format!("{} AS {c}", self.col_expr(&subject.question_table, c, f)))
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT \"paper_id\" AS paper_id, {list} FROM {t} WHERE \"paper_id\" = ?1 ORDER BY CAST(COALESCE(\"number\",0) AS INTEGER), \"number\""
        );
        let rows = self.query_rows(&sql, &[&paper_id])?;
        Ok(rows
            .iter()
            .map(|r| Question {
                paper_id: paper_id.to_string(),
                number: row_i64(r, "number").unwrap_or(0),
                qtype: row_str(r, "qtype"),
                stem: row_str(r, "stem"),
                options: row_list(r, "options"),
                analysis: row_str(r, "analysis"),
                score: row_f64(r, "score").unwrap_or(0.0),
                difficulty: row_f64(r, "difficulty"),
                chapter: row_str(r, "chapter"),
                points: row_list(r, "points"),
                subject_key: subject.key.clone(),
                paper_title: String::new(),
                updated_at: row_str(r, "updated_at"),
            })
            .collect())
    }

    /// 组卷里的题目：字段与 `questions` 一致，只是换到 cq_* 表。
    pub fn composed_questions(&self, subject_key: &str, paper_id: &str) -> Result<Vec<Question>> {
        let Some(subject) = self.subject_tables(subject_key) else {
            return Ok(Vec::new());
        };
        if subject.composed_question_table.is_empty() {
            return Ok(Vec::new());
        }
        let t = ident(&subject.composed_question_table)?;
        let fields = [
            ("number", "0"),
            ("qtype", "''"),
            ("stem", "''"),
            ("options", "''"),
            ("analysis", "''"),
            ("score", "0"),
            ("difficulty", "NULL"),
            ("chapter", "''"),
            ("points", "''"),
            ("updated_at", "''"),
        ];
        let list = fields
            .iter()
            .map(|(c, f)| {
                format!(
                    "{} AS {c}",
                    self.col_expr(&subject.composed_question_table, c, f)
                )
            })
            .collect::<Vec<_>>()
            .join(", ");
        let sql = format!(
            "SELECT \"paper_id\" AS paper_id, {list} FROM {t} WHERE \"paper_id\" = ?1 ORDER BY CAST(COALESCE(\"number\",0) AS INTEGER), \"number\""
        );
        let rows = self.query_rows(&sql, &[&paper_id])?;
        Ok(rows
            .iter()
            .map(|r| Question {
                paper_id: paper_id.to_string(),
                number: row_i64(r, "number").unwrap_or(0),
                qtype: row_str(r, "qtype"),
                stem: row_str(r, "stem"),
                options: row_list(r, "options"),
                analysis: row_str(r, "analysis"),
                score: row_f64(r, "score").unwrap_or(0.0),
                difficulty: row_f64(r, "difficulty"),
                chapter: row_str(r, "chapter"),
                points: row_list(r, "points"),
                subject_key: subject.key.clone(),
                paper_title: String::new(),
                updated_at: row_str(r, "updated_at"),
            })
            .collect())
    }

    /// Question-bank browsing: filter by qtype and full-text-ish stem search.
    pub fn question_bank(
        &self,
        subject_key: Option<&str>,
        qtype: &str,
        search: &str,
        limit: usize,
    ) -> Result<Vec<Question>> {
        let subjects = match subject_key {
            Some(k) => self.subject_tables(k).into_iter().collect::<Vec<_>>(),
            None => self.discover_subjects()?,
        };
        let mut out = Vec::new();
        for s in subjects {
            if s.question_table.is_empty() || out.len() >= limit {
                continue;
            }
            let papers = self.papers(&s, "", 400)?;
            let title_of: HashMap<String, String> = papers
                .into_iter()
                .map(|p| (p.id.clone(), p.title))
                .collect();
            let Ok(t) = ident(&s.question_table) else {
                continue;
            };
            let fields = [
                ("number", "0"),
                ("qtype", "''"),
                ("stem", "''"),
                ("options", "''"),
                ("analysis", "''"),
                ("score", "0"),
                ("difficulty", "NULL"),
                ("chapter", "''"),
                ("points", "''"),
                ("updated_at", "''"),
            ];
            let list = fields
                .iter()
                .map(|(c, f)| format!("{} AS {c}", self.col_expr(&s.question_table, c, f)))
                .collect::<Vec<_>>()
                .join(", ");
            let mut clauses = Vec::new();
            let mut bound: Vec<String> = Vec::new();
            if !qtype.is_empty() {
                clauses.push("COALESCE(\"qtype\",'') = ?1".to_string());
                bound.push(qtype.to_string());
            }
            if !search.trim().is_empty() {
                clauses.push(format!(
                    "(COALESCE(\"stem\",'') LIKE ?{} OR COALESCE(\"analysis\",'') LIKE ?{})",
                    bound.len() + 1,
                    bound.len() + 1
                ));
                bound.push(format!("%{}%", search.trim()));
            }
            let where_sql = if clauses.is_empty() {
                String::new()
            } else {
                format!(" WHERE {}", clauses.join(" AND "))
            };
            let sql = format!(
                "SELECT \"paper_id\" AS paper_id, {list} FROM {t}{where_sql} ORDER BY COALESCE(\"updated_at\",'') DESC LIMIT {limit}"
            );
            let params: Vec<&dyn rusqlite::ToSql> =
                bound.iter().map(|v| v as &dyn rusqlite::ToSql).collect();
            let rows = self.query_rows(&sql, &params)?;
            for r in rows {
                let paper_id = row_str(&r, "paper_id");
                out.push(Question {
                    paper_title: title_of.get(&paper_id).cloned().unwrap_or_default(),
                    paper_id,
                    number: row_i64(&r, "number").unwrap_or(0),
                    qtype: row_str(&r, "qtype"),
                    stem: row_str(&r, "stem"),
                    options: row_list(&r, "options"),
                    analysis: row_str(&r, "analysis"),
                    score: row_f64(&r, "score").unwrap_or(0.0),
                    difficulty: row_f64(&r, "difficulty"),
                    chapter: row_str(&r, "chapter"),
                    points: row_list(&r, "points"),
                    subject_key: s.key.clone(),
                    updated_at: row_str(&r, "updated_at"),
                });
            }
        }
        out.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));
        out.truncate(limit);
        Ok(out)
    }

    pub fn stats(&self) -> Result<Stats> {
        let mut stats = Stats::default();
        for s in self.discover_subjects()? {
            let papers = self.count(&s.paper_table);
            let questions = if s.question_table.is_empty() {
                0
            } else {
                self.count(&s.question_table)
            };
            stats.papers += papers;
            stats.questions += questions;
            if papers > 0 || questions > 0 {
                stats.subjects += 1;
            }
            // Rough character volume, used for the "资料量" card.
            if !s.question_table.is_empty() {
                if let Ok(t) = ident(&s.question_table) {
                    if self.has_col(&s.question_table, "stem") {
                        let chars: i64 = self
                            .conn
                            .query_row(
                                &format!("SELECT COALESCE(SUM(LENGTH(\"stem\")),0) FROM {t}"),
                                [],
                                |r| r.get(0),
                            )
                            .unwrap_or(0);
                        stats.chars += chars as usize;
                    }
                }
            }
            stats.per_subject.push(SubjectStat {
                key: s.key,
                name: s.name,
                papers,
                questions,
            });
        }
        stats
            .per_subject
            .sort_by(|a, b| b.questions.cmp(&a.questions));
        stats.handouts = if self.has_table("handouts") {
            self.count("handouts")
        } else {
            0
        };
        Ok(stats)
    }

    pub fn handouts(&self) -> Result<Vec<Handout>> {
        if !self.has_table("handouts") {
            return Ok(Vec::new());
        }
        let cols = self.columns("handouts");
        let has = |c: &str| cols.iter().any(|x| x == c);
        let title = if has("title") { "\"title\"" } else { "''" };
        let subject = if has("subject") { "\"subject\"" } else { "''" };
        let cover = if has("cover_count") {
            "\"cover_count\""
        } else {
            "0"
        };
        let updated = if has("updated_at") {
            "\"updated_at\""
        } else {
            "''"
        };
        let content_len = if has("content") {
            "LENGTH(\"content\")"
        } else {
            "0"
        };
        let order = if has("updated_at") {
            "ORDER BY \"updated_at\" DESC"
        } else {
            ""
        };
        let sql = format!(
            "SELECT \"id\" AS id, {title} AS title, {subject} AS subject, {cover} AS cover_count, {updated} AS updated_at, {content_len} AS chars FROM \"handouts\" {order}"
        );
        let rows = self.query_rows(&sql, &[])?;
        Ok(rows
            .iter()
            .map(|r| Handout {
                id: row_str(r, "id"),
                title: row_str(r, "title"),
                content: String::new(),
                cover_count: row_i64(r, "cover_count").unwrap_or(0),
                subject: row_str(r, "subject"),
                updated_at: row_str(r, "updated_at"),
            })
            .collect())
    }

    pub fn handout(&self, id: &str) -> Result<Option<Handout>> {
        if !self.has_table("handouts") {
            return Ok(None);
        }
        let sql = "SELECT * FROM \"handouts\" WHERE \"id\" = ?1 LIMIT 1";
        let rows = self.query_rows(sql, &[&id])?;
        Ok(rows.first().map(|r| Handout {
            id: row_str(r, "id"),
            title: row_str(r, "title"),
            content: row_str(r, "content"),
            cover_count: row_i64(r, "cover_count").unwrap_or(0),
            subject: row_str(r, "subject"),
            updated_at: row_str(r, "updated_at"),
        }))
    }

    /// Persist the basket as a composed paper (`cp_*` / `cq_*`), the same place
    /// the web app stores "我的组卷".
    pub fn save_composed(
        &mut self,
        key: &str,
        title: &str,
        items: &[BasketItem],
    ) -> Result<String> {
        let Some(subject) = self.subject_tables(key) else {
            anyhow::bail!("未知学科");
        };
        let cp = ident(&subject.composed_paper_table)?;
        let cq = ident(&subject.composed_question_table)?;
        self.conn.execute_batch(&format!(
            "CREATE TABLE IF NOT EXISTS {cp} (\"id\" TEXT PRIMARY KEY, \"title\" TEXT, \"year\" INTEGER, \"region\" TEXT, \"exam_type\" TEXT, \"grade\" TEXT, \"subject\" TEXT, \"owner_id\" TEXT, \"created_at\" TEXT, \"updated_at\" TEXT);
             CREATE TABLE IF NOT EXISTS {cq} (\"paper_id\" TEXT NOT NULL, \"number\" INTEGER NOT NULL, \"qtype\" TEXT, \"stem\" TEXT, \"options\" TEXT, \"analysis\" TEXT, \"score\" REAL, \"difficulty\" REAL, \"chapter\" TEXT, \"points\" TEXT, \"created_at\" TEXT, PRIMARY KEY (\"paper_id\",\"number\"));"
        ))?;
        let id = format!(
            "cp{}{}",
            chrono::Utc::now().format("%Y%m%d%H%M%S"),
            items.len()
        );
        let ts = now();
        let subject_name = subject_def(key)
            .map(|s| s.name.to_string())
            .unwrap_or_default();
        self.conn.execute(
            &format!(
                "INSERT INTO {cp} (\"id\",\"title\",\"subject\",\"owner_id\",\"created_at\",\"updated_at\") VALUES (?1,?2,?3,'local',?4,?4)"
            ),
            params![id, title, subject_name, ts],
        )?;
        for (i, item) in items.iter().enumerate() {
            self.conn.execute(
                &format!(
                    "INSERT INTO {cq} (\"paper_id\",\"number\",\"qtype\",\"stem\",\"options\",\"analysis\",\"score\",\"created_at\") VALUES (?1,?2,?3,?4,?5,'',?6,?7)"
                ),
                params![
                    id,
                    (i + 1) as i64,
                    item.qtype,
                    item.stem,
                    serde_json::to_string(&item.options).unwrap_or_else(|_| "[]".into()),
                    item.score,
                    ts
                ],
            )?;
        }
        Ok(id)
    }

    pub fn delete_composed(&mut self, key: &str, id: &str) -> Result<()> {
        let Some(subject) = self.subject_tables(key) else {
            anyhow::bail!("未知学科");
        };
        let cp = ident(&subject.composed_paper_table)?;
        let cq = ident(&subject.composed_question_table)?;
        if self.has_table(&subject.composed_question_table) {
            self.conn.execute(
                &format!("DELETE FROM {cq} WHERE \"paper_id\" = ?1"),
                params![id],
            )?;
        }
        if self.has_table(&subject.composed_paper_table) {
            self.conn
                .execute(&format!("DELETE FROM {cp} WHERE \"id\" = ?1"), params![id])?;
        }
        Ok(())
    }

    pub fn composed_papers(&self) -> Result<Vec<Paper>> {
        let mut out = Vec::new();
        for s in self.discover_subjects()? {
            if !self.has_table(&s.composed_paper_table) {
                continue;
            }
            let base = self.paper_select(&s.composed_paper_table);
            let rows = self.query_rows(&format!("{base} LIMIT 300"), &[])?;
            let mut counts = HashMap::new();
            if !s.composed_question_table.is_empty() && self.has_table(&s.composed_question_table) {
                let cq = ident(&s.composed_question_table)?;
                if let Ok(rows) = self.query_rows(
                    &format!("SELECT \"paper_id\", COUNT(*) AS c, COALESCE(SUM(\"score\"),0) AS s FROM {cq} GROUP BY \"paper_id\""),
                    &[],
                ) {
                    for r in rows {
                        counts.insert(
                            row_str(&r, "paper_id"),
                            (
                                row_i64(&r, "c").unwrap_or(0) as usize,
                                row_f64(&r, "s").unwrap_or(0.0),
                            ),
                        );
                    }
                }
            }
            for r in rows {
                let c = counts.get(&row_str(&r, "id")).copied();
                out.push(self.paper_from_row(&r, &s, c));
            }
        }
        out.sort_by(|a, b| b.created_at.cmp(&a.created_at));
        Ok(out)
    }

    pub fn chars_of(&self, table: &str) -> usize {
        if !self.has_col(table, "stem") {
            return 0;
        }
        let Ok(t) = ident(table) else { return 0 };
        self.conn
            .query_row(
                &format!("SELECT COALESCE(SUM(LENGTH(\"stem\")),0) FROM {t}"),
                [],
                |r| r.get::<_, i64>(0),
            )
            .unwrap_or(0) as usize
    }
}
