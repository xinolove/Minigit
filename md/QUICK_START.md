# MiniGit 快速使用指南

## 基本命令

### 1. 初始化仓库
```bash
cargo run -- init
```
在当前目录创建`.minigit`目录结构

### 2. 添加文件到暂存区
```bash
cargo run -- add test.txt
cargo run -- add README.md
```
添加单个或多个文件到暂存区

### 3. 查看仓库状态
```bash
cargo run -- status
```
显示：
- 暂存区中的文件列表
- 对象库中的所有对象

### 4. 创建提交
```bash
cargo run -- commit -m "first commit"
cargo run -- commit -m "Add new feature"
```
根据暂存区的文件创建新的提交

### 5. 查看提交历史
```bash
cargo run -- log
```
按时间戳从新到旧显示所有提交

### 6. 检出提交
```bash
cargo run -- checkout <commit_id>
```
恢复指定提交的所有文件到工作目录

---

## 完整工作流示例

```bash
# 1. 初始化仓库
cargo run -- init

# 2. 创建或编辑文件
echo "Hello, MiniGit!" > hello.txt

# 3. 添加文件
cargo run -- add hello.txt

# 4. 查看状态
cargo run -- status

# 5. 创建提交
cargo run -- commit -m "Initial commit"

# 6. 再次修改文件
echo "Hello, MiniGit 2.0!" > hello.txt

# 7. 再次添加并提交
cargo run -- add hello.txt
cargo run -- commit -m "Update content"

# 8. 查看日志
cargo run -- log

# 9. 检出第一个提交
cargo run -- checkout <first-commit-id>

# 10. 再次查看日志验证
cargo run -- log
```

---

## 文件结构说明

```
.minigit/
├── objects/           # 存储文件内容的对象库
├── commits/           # 存储提交信息（JSON格式）
└── index              # 暂存区索引（文本文件）

格式说明：
- index: filename:hash (每行一个)
- commits: {commit_id}.json (包含元数据和文件列表)
```

---

## 注意事项

1. **文件重复追踪**: 同一文件不能被多次添加，再次运行add会提示已追踪

2. **提交ID**: 使用完整的32位十六进制字符串来检出提交

3. **工作目录**: 所有命令需要在包含`.minigit`的目录中执行

4. **文件恢复**: checkout会覆盖工作目录中的文件，请谨慎使用

---

## 测试

运行单元测试：
```bash
cargo test
```

这将运行所有hash相关的测试：
- 哈希值一致性
- 不同内容产生不同哈希
- 空内容的哈希值验证

---

**提示**: 查看 `IMPROVEMENTS.md` 了解项目的改进情况和建议
