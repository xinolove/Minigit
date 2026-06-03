use std::fs;

/// 保存对象（二进制数据）到版本库
/// 
/// # 参数
/// * `hash` - 文件的SHA256哈希值，用作文件名
/// * `content` - 文件的二进制内容
/// 
/// # 返回
/// 如果保存成功返回Ok(())，失败返回IO错误
pub fn save_object(hash: &str, content: &[u8]) -> std::io::Result<()> {
    fs::write(format!(".minigit/objects/{hash}"), content)
}
