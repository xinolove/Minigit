use crate::repository::Repository;

/// 初始化MiniGit仓库
/// 
/// 在当前目录创建.minigit目录结构，包括objects、commits目录和index文件
pub fn execute() {
    match Repository::init() {
        Ok(_) => println!("Repository initialized"),
        Err(e) => println!("Error: {}", e),
    }
}
