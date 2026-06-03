use std::fs;
use std::path::Path;
use crate::error::MiniGitError;

/// 代表MiniGit仓库
/// 负责初始化和检查仓库的有效性
pub struct Repository;

impl Repository {
    /// 初始化一个新的MiniGit仓库
    /// 
    /// 创建必要的目录结构：
    /// - .minigit/objects/   用于存储文件对象
    /// - .minigit/commits/   用于存储提交信息
    /// - .minigit/index      用于追踪已暂存的文件
    /// 
    /// # 返回
    /// 如果初始化成功返回Ok(())，失败返回错误信息
    pub fn init() -> Result<(), MiniGitError> {
        fs::create_dir_all(".minigit/objects")?;
        fs::create_dir_all(".minigit/commits")?;
        fs::write(".minigit/index", "")?;
        Ok(())
    }

    /// 检查当前目录是否是一个有效的MiniGit仓库
    /// 
    /// # 返回
    /// 如果.minigit目录存在返回true，否则返回false
    pub fn exists() -> bool {
        Path::new(".minigit").exists()
    }
}
