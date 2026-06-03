# MiniGit

## 项目简介

MiniGit 是使用 Rust 实现的轻量级版本管理工具，
模仿 Git 的基本工作流程。

支持：

- init
- add
- commit
- status
- log
- checkout

---

## 项目结构

src
├── command
├── object
├── repository
├── storage
└── error

---

## 运行方式

cargo run -- init

cargo run -- add test.txt

cargo run -- commit -m "first commit"

cargo run -- status

cargo run -- log

cargo run -- checkout <commit_id>

---

## 技术栈

Rust
Clap
Serde
SHA256
Chrono

---

## 实现原理

init:
创建 .minigit 仓库

add:
计算文件 SHA256
存入 objects

commit:
生成 Commit 对象
序列化为 JSON

status:
查看暂存区和对象库

log:
查看历史提交

checkout:
恢复历史版本