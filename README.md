# Rust 速成课（给 Python 开发者）

每一课都是能跑的程序。程序开头直接回答两件事：这个特性在干什么，Python 里有没有同等的东西。

## 怎么跑

从 https://rustup.rs 安装 Rust。每一课都一样：

```bash
cd lessons/01-hello && cargo run
```

第 19 课还可以跑 `cargo test`。

## 目录

| 目录 | 主题 |
| --- | --- |
| `01-hello` | 程序和 cargo，对比 python 脚本 |
| `02-variables` | 变量、mut、遮蔽，对比赋值 |
| `03-types` | 静态类型，对比动态类型 |
| `04-functions` | 函数，对比 def |
| `05-ownership` | 所有权，Python 没有对应机制 |
| `06-borrowing` | 借用，Python 没有借用检查 |
| `07-strings` | String 与 &str，对比 str |
| `08-structs` | 结构体，对比 class / dataclass |
| `09-enums-option` | 枚举和 Option，对比 None |
| `10-result` | Result，对比 try/except |
| `11-pattern-matching` | match，对比 Python match |
| `12-collections` | Vec 和 HashMap，对比 list / dict |
| `13-iterators` | 迭代器，对比推导式 |
| `14-traits` | trait，对比协议 / ABC |
| `15-generics` | 泛型，对比 TypeVar |
| `16-lifetimes` | 生命周期，Python 没有 |
| `17-modules` | 模块，对比 import |
| `18-closures` | 闭包，对比 lambda |
| `19-testing` | 测试，对比 pytest |
| `20-threads` | 线程，对比 threading |
| `21-cli` | 小项目：统计文件的行、词、字节 |
