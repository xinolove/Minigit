use std::fs;

use crate::repository::Repository;
use chrono::Utc;

use crate::object::commit::Commit;
use crate::storage::hash::generate_hash;
use crate::storage::storable::Storable;

/// 创建一次新的提交
/// 
/// 读取index中的所有文件，创建Commit对象，保存到commits目录，
/// 显示提交ID的前8位
/// 
/// # 参数
/// * `message` - 提交信息
pub fn execute(message: &str) {

    if !Repository::exists() {
        println!("Not a MiniGit repository");
        return;
    }

    let index =
        fs::read_to_string(".minigit/index")
            .unwrap_or_default();

    let files: Vec<String> =
        index.lines()
            .map(|s| s.to_string())
            .collect();

    let timestamp = Utc::now();

    let commit_id =
        generate_hash(
            format!(
                "{}{}",
                message,
                timestamp.timestamp()
            )
            .as_bytes()
        );

    let commit = Commit {
        id: commit_id.clone(),
        message: message.to_string(),
        timestamp,
        files,
    };

    commit.save().unwrap();

    println!(
        "Commit success: {}",
        &commit_id[..8]
    );
}