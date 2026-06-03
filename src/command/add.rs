use std::fs;
use crate::repository::Repository;
use crate::storage::hash::generate_hash;
use crate::storage::file_store::save_object;
use crate::object::blob::Blob;

/// 将文件添加到暂存区
/// 
/// 读取文件内容，计算其SHA256哈希值，保存到对象库，
/// 并在索引中记录文件到哈希的映射关系
/// 
/// # 参数
/// * `file` - 要添加的文件路径
pub fn execute(file: &str) {

    if !Repository::exists() {
        println!("Not a MiniGit repository");
        return;
    }

    let content = match fs::read(file) {
        Ok(c) => c,
        Err(e) => {
            println!("{}", e);
            return;
        }
    };

    let hash = generate_hash(&content);
    let _blob = Blob {
        hash: hash.clone(),
        file_name: file.to_string(),
    };

    if let Err(e) = save_object(&hash, &content) {
        println!("{}", e);
        return;
    }

    let mut current = fs::read_to_string(".minigit/index").unwrap_or_default();
    
    // 检查文件是否已被追踪
    if current.lines().any(|line| line.starts_with(&format!("{}:", file))) {
        println!("File {} already tracked", file);
        return;
    }
    
    current.push_str(&format!("{file}:{hash}\n"));
    if let Err(e) = fs::write(".minigit/index", current) {
        println!("Error writing index: {}", e);
        return;
    }

    println!("Added {}", file);
}
