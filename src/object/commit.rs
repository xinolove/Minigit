use serde::{Serialize, Deserialize};
use chrono::{DateTime, Utc};

use crate::storage::storable::Storable;
use crate::error::MiniGitError;

/// 代表一次提交（Commit）
/// 包含提交的元数据和文件快照信息
#[derive(Serialize, Deserialize)]
pub struct Commit {
    /// 提交的唯一标识符（SHA256哈希）
    pub id: String,
    /// 提交信息
    pub message: String,
    /// 提交时间戳
    pub timestamp: DateTime<Utc>,
    /// 本次提交包含的文件列表，格式为"filename:hash"
    pub files: Vec<String>,
}

impl Storable for Commit {

    fn save(
        &self
    ) -> Result<(), MiniGitError> {

        let json =
            serde_json::to_string_pretty(self)
                .unwrap();

        std::fs::write(
            format!(
                ".minigit/commits/{}.json",
                self.id
            ),
            json
        )?;

        Ok(())
    }
}