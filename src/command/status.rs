use std::fs;
use crate::repository::Repository;

/// 显示仓库状态
/// 
/// 列出：
/// 1. 暂存区中的文件（从index读取）
/// 2. 对象库中的所有对象（文件）
pub fn execute() {
    if !Repository::exists() {
        println!("Not a MiniGit repository");
        return;
    }

    println!("========== STATUS ==========");

    let index =
        fs::read_to_string(".minigit/index")
            .unwrap_or_default();

    if index.is_empty() {

        println!("No tracked files");

        return;
    }

    println!("Tracked Files:");

    for line in index.lines() {

        let parts: Vec<&str> =
            line.split(':').collect();

        if parts.len() == 2 {

            println!(
                "{}",
                parts[0]
            );
        }
    }

    println!();

    println!("Objects:");

    let entries =
        fs::read_dir(".minigit/objects")
            .unwrap();

    for entry in entries {

        let entry = entry.unwrap();

        println!(
            "{}",
            entry.file_name()
                .to_string_lossy()
        );
    }
}