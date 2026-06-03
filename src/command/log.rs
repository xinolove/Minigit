use std::fs;

use crate::object::commit::Commit;

/// 显示所有提交历史
/// 
/// 读取commits目录中的所有提交，按时间戳从新到旧排序后显示
/// 每次提交显示：ID、消息、时间戳、文件数量
pub fn execute() {

    println!("========== LOG ==========");

    let commits_dir = ".minigit/commits";
    if !std::path::Path::new(commits_dir).exists() {
        println!("No commits yet");
        return;
    }

    let entries = match fs::read_dir(commits_dir) {
        Ok(e) => e,
        Err(e) => {
            println!("Error reading commits: {}", e);
            return;
        }
    };

    let mut commits = Vec::new();
    for entry in entries {
        let path = match entry {
            Ok(e) => e.path(),
            Err(e) => {
                println!("Error reading entry: {}", e);
                continue;
            }
        };

        let content = match fs::read_to_string(&path) {
            Ok(c) => c,
            Err(e) => {
                println!("Error reading file: {}", e);
                continue;
            }
        };

        let commit: Commit = match serde_json::from_str(&content) {
            Ok(c) => c,
            Err(e) => {
                println!("Error parsing commit: {}", e);
                continue;
            }
        };
        commits.push(commit);
    }

    // 按时间戳排序（最新的在前）
    commits.sort_by(|a, b| b.timestamp.cmp(&a.timestamp));

    for commit in commits {
        println!(
            "{}",
            commit.id
        );

        println!(
            "Message: {}",
            commit.message
        );

        println!(
            "Time: {}",
            commit.timestamp
        );

        println!(
            "Files: {}",
            commit.files.len()
        );

        println!(
            "------------------------"
        );
    }
}