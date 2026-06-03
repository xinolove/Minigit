# MiniGit 实验报告

## 一、项目简介

本项目为一个基于 Rust 的轻量级版本管理工具 MiniGit。它模拟 Git 的基本操作流程，实现了仓库初始化、文件添加、提交记录、状态查看、提交历史和检出功能。

- 项目名称：MiniGit
- 语言：Rust
- 依赖：clap、serde、serde_json、sha2、chrono、thiserror、hex
- GitHub 链接：<填写你的 GitHub 链接>

## 二、小组成员分工（单人不需要）

本次实验为个人完成，所有模块设计与实现、测试与文档均由本人独立完成。

## 三、项目结构

项目主要目录结构如下：

```
Cargo.toml
README.md
src/
  main.rs
  command/
    add.rs
    checkout.rs
    commit.rs
    init.rs
    log.rs
    status.rs
    mod.rs
  object/
    blob.rs
    commit.rs
    mod.rs
  repository/
    mod.rs
    repo.rs
  storage/
    file_store.rs
    hash.rs
    mod.rs
    storable.rs
  error/
    error.rs
    mod.rs
```

其中：

- `src/main.rs`：命令行入口，解析命令并调用具体命令处理逻辑。
- `src/command`：存放各个子命令实现。
- `src/object`：定义对象模型，包含 Blob 和 Commit 结构。
- `src/repository`：负责仓库初始化和判断仓库存在性。
- `src/storage`：实现哈希计算、对象写入和存储接口。
- `src/error`：定义项目统一错误类型。

## 四、设计与实现

### 系统设计

MiniGit 采用模块化设计，职责分离清晰。整体流程如下：

1. 初始化仓库：创建 `.minigit` 目录及子目录和索引文件。
2. 添加文件：读取文件内容，计算 SHA256 哈希，写入对象库，并将文件名与哈希映射保存到 `.minigit/index`。
3. 提交记录：读取索引文件，生成包含文件列表和元数据的 Commit 对象，并保存到 `.minigit/commits`。
4. 状态查看：读取索引文件和对象目录，展示当前暂存文件和对象列表。
5. 提交历史：读取 commits 目录中的 JSON 文件，按时间排序后展示提交历史。
6. 检出提交：根据指定 commit_id 将已提交文件恢复到工作目录。

### 关键实现思路

- 使用 `clap` 解析命令行参数，定义 `init/add/commit/status/log/checkout` 命令。
- 使用 `sha2` 计算 SHA256 哈希，作为对象唯一标识。
- 使用 `serde_json` 进行 Commit 对象序列化和反序列化。
- 使用 `thiserror` 定义统一错误类型 `MiniGitError`，提升错误处理能力。
- 将存储接口抽象为 `Storable` trait，便于后续扩展。

## 五、各模块详细说明

### 1. `src/main.rs`

负责解析命令行参数并分发：

- `Init`：调用 `command::init::execute()`
- `Add`：调用 `command::add::execute(file)`
- `Commit`：调用 `command::commit::execute(message)`
- `Status`：调用 `command::status::execute()`
- `Log`：调用 `command::log::execute()`
- `Checkout`：调用 `command::checkout::execute(commit_id)`

### 2. `src/repository/repo.rs`

- `Repository::init()`：创建项目目录结构 `.minigit/objects`、`.minigit/commits`、`.minigit/index`。
- `Repository::exists()`：检查 `.minigit` 是否存在，作为命令执行前置条件。

### 3. `src/command/init.rs`

实现仓库初始化逻辑，输出初始化结果。

### 4. `src/command/add.rs`

- 读取指定文件内容并计算 SHA256 哈希。
- 保存对象到 `.minigit/objects/<hash>`。
- 将文件路径与哈希写入 `.minigit/index`。
- 增加重复文件检查，若文件已存在索引，则不会重复添加。

该模块体现了 Rust 的文件 IO、字符串处理和错误处理能力。

### 5. `src/command/commit.rs`

- 读取 `.minigit/index`，将所有暂存文件列表封装为 Commit 对象。
- 生成提交 ID：使用提交信息与时间戳组合哈希。
- 使用 `serde_json` 序列化 Commit 对象并保存到 `.minigit/commits/<id>.json`。

### 6. `src/command/status.rs`

- 展示当前索引中的文件名。
- 列出对象目录中的所有对象哈希文件。

### 7. `src/command/log.rs`

- 读取 `.minigit/commits` 目录中所有提交 JSON 文件。
- 反序列化为 Commit 对象。
- 按时间戳排序并输出提交 ID、信息、时间和文件数。
- 添加了健壮的错误处理，避免目录不存在或文件格式错误导致程序崩溃。

### 8. `src/command/checkout.rs`

- 根据给定 commit_id 查找对应 JSON 文件。
- 反序列化 Commit 对象，读取提交文件列表。
- 逐个从对象目录读取文件内容并写回工作目录。
- 对单个文件恢复失败进行处理，保证其他文件仍能继续恢复。

### 9. `src/object/blob.rs`

- 定义 Blob 结构：`hash` 与 `file_name`。
- 实现 `Storable` trait，但实际保存逻辑由 `command/add.rs` 中的文件写入完成。

### 10. `src/object/commit.rs`

- 定义 Commit 结构：`id`、`message`、`timestamp`、`files`。
- 实现 `Storable` trait，将 Commit 序列化为 JSON 保存到 commits 目录。

### 11. `src/storage/hash.rs`

- 实现 `generate_hash()` 函数，使用 `sha2::Sha256` 计算 SHA256 哈希。
- 编写了多个单元测试，验证哈希长度、一致性、差异性和空内容结果。

### 12. `src/storage/file_store.rs`

- 定义 `save_object()`，将对象文件写入 `.minigit/objects`。

### 13. `src/error/error.rs`

- 定义统一错误类型 `MiniGitError`，支持 IO 错误、JSON 错误和通用错误文本。

## 六、运行截图

以下是实验运行过程需截图的关键步骤：

1. 目录结构截图（VS Code 左侧目录树）。
2. `cargo run -- init` 运行结果。
3. `cargo run -- add test.txt` 运行结果。
4. `cargo run -- commit -m "first commit"` 运行结果。
5. `cargo run -- status` 运行结果。
6. `cargo run -- log` 运行结果。
7. `cargo run -- checkout <commit_id>` 运行结果。
8. `cargo test` 测试结果。

### 运行截图示例

#### 目录结构

![项目结构截图](../png/build.png)

#### 初始化仓库

![init](../png/init.png)

#### 添加文件

![add](../png/add.png)

#### 创建提交

![commit](../png/commit.png)

#### 查看状态

![status](../png/status.png)

#### 查看日志

![log](../png/log.png)

#### 检出提交

![checkout](../png/checkout.png)

#### 测试结果

![test](../png/test.png)

## 七、遇到的问题与解决方法

### 问题一：命令执行时出现终端错误

- 现象：使用 `tail` 等 Linux 风格命令导致 PowerShell 输出异常，或者误用 `cargo init` 在已有项目目录执行失败。
- 解决：直接使用 `cargo check` / `cargo build` / `cargo test`，并使用 PowerShell 的 `Select-Object -Last` 查看最后几行输出。

### 问题二：`unwrap()` 导致程序稳定性差

- 现象：某些命令中直接使用了 `unwrap()`，如果文件不存在或目录缺失会 panic。
- 解决：统一使用 `match` 和 `Result` 处理错误，改为打印提示并提前返回，提升程序安全性。

### 问题三：重复添加文件导致索引重复

- 现象：同一个文件多次执行 `add` 后，`.minigit/index` 中会出现重复条目。
- 解决：在 `command/add.rs` 中增加对索引内容的检查，若文件已存在则提示“File already tracked”。

### 问题四：日志输出顺序不固定

- 现象：`log` 命令直接遍历目录，提交历史顺序可能不稳定。
- 解决：读取所有提交后按时间戳排序，确保输出结果从新到旧。

### 问题五：检出命令不够健壮

- 现象：如果某个对象文件丢失或写入失败，会导致整个 checkout 中断。
- 解决：对每个文件恢复过程加错处理，单个文件失败时继续处理其他文件。

## 八、其他需要说明的内容（如果有）

- 本项目使用 AI 辅助检查与优化，包括错误处理和文档补充。
- 实验报告中使用了 `QUICK_START.md` 和 `IMPROVEMENTS.md` 两个辅助文档，便于项目总结和后续扩展。
- 实验过程中重点关注了 Rust 的模块化设计、错误处理以及数据序列化。

## 九、总结

本次实验完成了 MiniGit 的基本功能实现，包含：仓库初始化、文件添加、提交记录、状态查看、提交历史和检出操作。项目已通过 `cargo check` 和 `cargo test`，测试结果稳定。

在实现过程中，重点加强了程序的健壮性和错误处理，避免直接使用 `unwrap()` 导致异常崩溃。同时补充了文档注释和项目说明，提升代码可读性。

后续可继续扩展的方向包括：

- 支持部分提交 ID 匹配。
- 增加 `remove` / `reset` 命令以管理暂存区。
- 添加分支管理和 diff 查看功能。
- 引入 `.gitignore` 风格的忽略文件机制。

本项目已具备完整的实验设计、实现和测试基础，适合作为 Rust 学习型版本管理工具的实验成果展示。