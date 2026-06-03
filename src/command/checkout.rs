use std::fs;

use crate::object::commit::Commit;

/// 检出指定的提交
/// 
/// 根据提交ID查找对应的提交对象，读取其包含的文件列表，
/// 从对象库中恢复这些文件到工作目录
/// 
/// # 参数
/// * `commit_id` - 要检出的提交ID
pub fn execute(
    commit_id: &str
) {

    let path =
        format!(
            ".minigit/commits/{}.json",
            commit_id
        );

    let content =
        match fs::read_to_string(
            &path
        ) {

            Ok(c) => c,

            Err(e) => {

                println!(
                    "Commit not found: {}",
                    e
                );

                return;
            }
        };

    let commit: Commit =
        match serde_json::from_str(&content) {
            Ok(c) => c,
            Err(e) => {
                println!("Error parsing commit: {}", e);
                return;
            }
        };

    println!(
        "Checking out {}",
        commit.id
    );

    for file in commit.files {

        let parts:
            Vec<&str> =
            file.split(':')
                .collect();

        if parts.len() != 2 {

            continue;
        }

        let file_name =
            parts[0];

        let hash =
            parts[1];

        let object_path =
            format!(
                ".minigit/objects/{}",
                hash
            );

        let bytes =
            match fs::read(&object_path) {
                Ok(b) => b,
                Err(e) => {
                    println!("Error reading object {}: {}", hash, e);
                    continue;
                }
            };

        if let Err(e) = fs::write(file_name, bytes) {
            println!("Error writing file {}: {}", file_name, e);
            continue;
        }

        println!(
            "Restored {}",
            file_name
        );
    }

    println!(
        "Checkout complete"
    );
}