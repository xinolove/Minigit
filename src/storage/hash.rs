use sha2::{Digest, Sha256};

/// 使用SHA256算法生成内容的哈希值
/// 
/// # 参数
/// * `content` - 要哈希的字节数据
/// 
/// # 返回
/// 返回十六进制编码的哈希字符串（64个字符）
pub fn generate_hash(content: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(content);
    hex::encode(hasher.finalize())
}

#[cfg(test)]
mod tests {

    use super::*;

    #[test]
    fn test_hash_generation() {

        let hash =
            generate_hash(
                b"hello"
            );

        assert_eq!(
            hash.len(),
            64
        );
    }

    #[test]
    fn test_hash_consistency() {
        let content = b"test content";
        let hash1 = generate_hash(content);
        let hash2 = generate_hash(content);
        
        // 相同内容应该生成相同的哈希值
        assert_eq!(hash1, hash2);
    }

    #[test]
    fn test_hash_difference() {
        let hash1 = generate_hash(b"content1");
        let hash2 = generate_hash(b"content2");
        
        // 不同的内容应该生成不同的哈希值
        assert_ne!(hash1, hash2);
    }

    #[test]
    fn test_empty_content() {
        let hash = generate_hash(b"");
        
        // 空内容的SHA256哈希
        assert_eq!(
            hash,
            "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
        );
    }
}