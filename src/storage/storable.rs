use crate::error::MiniGitError;

/// 表示可以被保存到仓库的对象的特性
/// 
/// 实现此特性的类型能够将自己的数据持久化到磁盘
pub trait Storable {

    /// 将对象保存到仓库
    /// 
    /// # 返回
    /// 如果保存成功返回Ok(())，失败返回错误信息
    fn save(
        &self
    ) -> Result<
        (),
        MiniGitError
    >;
}