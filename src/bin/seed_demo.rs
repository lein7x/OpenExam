//! 生成一份示例题库，方便在没接过网页版数据时试用界面。
//!
//! 用法：
//!   cargo run --bin seed_demo            # 写到 <config_dir>/OpenExam/示例题库/openexam.db
//!   cargo run --bin seed_demo -- /tmp/x.db
//!
//! 目标已存在时直接报错，不会覆盖真实题库。

use std::path::PathBuf;

use openexam::app::config_dir;

fn main() {
    let path = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| config_dir().join("示例题库").join("openexam.db"));

    match openexam::seed::seed(&path) {
        Ok(()) => println!("示例题库已写入 {}", path.display()),
        Err(e) => {
            eprintln!("生成失败：{e:#}");
            std::process::exit(1);
        }
    }
}
