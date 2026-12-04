//! 数据层回归：示例库 → 打开 → 读卷/读题 → 选题 → 组卷 → 删组卷。

use std::path::PathBuf;

use leinexam::db::Database;
use leinexam::models::{BasketItem, Question};
use leinexam::{models, seed};

fn temp_path() -> PathBuf {
    let dir = std::env::temp_dir().join(format!("leinexam-test-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir.join("leinexam.db")
}

#[test]
fn seed_then_browse_then_compose() {
    let path = temp_path();
    let _ = std::fs::remove_file(&path);
    seed::seed(&path).expect("seed");

    let db = Database::open(&path).expect("open");

    let stats = db.stats().expect("stats");
    assert!(stats.papers >= 5, "papers = {}", stats.papers);
    assert!(stats.questions > 10, "questions = {}", stats.questions);
    assert!(stats.handouts >= 3);

    let subjects = db.discover_subjects().expect("subjects");
    let physics = subjects
        .iter()
        .find(|s| s.key == "gz_wl")
        .expect("gz_wl discovered");
    assert_eq!(physics.paper_table, "p_gz_wl");
    assert_eq!(physics.question_table, "q_gz_wl");

    let papers = db.papers(physics, "", 100).expect("papers");
    assert!(!papers.is_empty());

    let first = &papers[0];
    let qs = db
        .questions(&first.subject_key, &first.id)
        .expect("questions");
    assert!(!qs.is_empty(), "paper {} has no questions", first.title);
    assert!(qs.iter().all(|q| q.subject_key == first.subject_key));

    let (key, paper_title, q) = (
        first.subject_key.clone(),
        first.title.clone(),
        qs[0].clone(),
    );
    let bank: Vec<Question> = db.question_bank(Some(&key), "", "", 50).expect("bank");
    assert!(!bank.is_empty());
    assert!(bank.iter().any(|b| b.paper_title == paper_title));

    let mut db = db;
    let mut item = BasketItem::from_question(&q);
    item.paper_title = paper_title.clone();
    let items = vec![
        item.clone(),
        BasketItem::from_question(&qs.get(1).cloned().unwrap_or(q)),
    ];

    let composed_id = db
        .save_composed(&key, "回归测试组卷", &items)
        .expect("save_composed");
    let composed = db.composed_papers().expect("composed list");
    assert!(composed.iter().any(|p| p.id == composed_id));
    assert_eq!(composed[0].question_count, items.len());

    let cqs = db
        .composed_questions(&key, &composed_id)
        .expect("composed questions");
    assert_eq!(cqs.len(), items.len());
    assert_eq!(cqs[0].number, 1);

    db.delete_composed(&key, &composed_id).expect("delete");
    let after = db.composed_papers().expect("composed list after");
    assert!(!after.iter().any(|p| p.id == composed_id));

    let handouts = db.handouts().expect("handouts");
    assert!(!handouts.is_empty());
    let h = db.handout(&handouts[0].id).expect("handout").expect("some");
    assert!(!h.content.is_empty());

    // 中文与 JSON 列表字段的容错
    let _ = models::subject_def("gz_wl").unwrap();
}
