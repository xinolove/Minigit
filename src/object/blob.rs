use serde::{Serialize, Deserialize};

/// 二进制大对象（Blob）
/// 代表版本管理系统中的文件对象
#[derive(Serialize, Deserialize)]
pub struct Blob {
    /// SHA256哈希值，用于唯一标识文件内容
    pub hash: String,
    /// 文件名
    pub file_name: String,
}

use crate::storage::storable::Storable;
use crate::error::MiniGitError;

impl Storable for Blob {

    fn save(
        &self
    ) -> Result<
        (),
        MiniGitError
    > {
        // Blob的保存由add命令的file_store::save_object处理
        // 这里只用于接口实现
        Ok(())
    }
}