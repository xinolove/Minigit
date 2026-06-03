use thiserror::Error;

/// MiniGit错误类型
#[derive(Error, Debug)]
pub enum MiniGitError {
    /// IO操作错误
    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    /// JSON序列化/反序列化错误
    #[error("JSON error: {0}")]
    JsonError(#[from] serde_json::error::Error),

    /// 其他错误
    #[error("Error: {0}")]
    Other(String),
}
