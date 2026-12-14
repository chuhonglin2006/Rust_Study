# Rust 后续学习计划(2026-12-14 → 2027-03-21,共 14 周)

> 依据:你上传的 `bin.zip`(37 个练习文件,从 `_1_hello_world` 到 `_37_智能指针`)。
> 基准日期:2026-12-14(周一)。每周从周一开始,Week 1 的第一天就是今天。

---

## 0. 怎么使用这份文档

**节奏假设**:工作日 1 个学习单元(1.5–2 小时),周末 2–3 个单元,每周合计约 12–16 小时。如果实际时间更少,只走带 ★ 的「必修线」(见 2.2),选修周可以跳过。

**每个学习单元的固定四步(90–120 分钟)**

| 步骤 | 时长 | 做什么 |
|---|---|---|
| ① 读 | 20–30 min | 读对应文档小节,只读不敲,先搞清「这个东西解决什么问题」 |
| ② 敲 | 40–50 min | 在 `src/bin` 里继续按 `_38_xxx.rs` 往后编号,沿用你现有的 `mod one/two/three` + 中文注释风格 |
| ③ 默写 | 20–30 min | 关掉文档和笔记,把今天最关键的一个例子重写一遍。编译不过先自己读报错修 |
| ④ 收尾 | 5 min | `cargo fmt` + `cargo clippy`,写一行「今天最容易错的点」 |

**卡住时的流程**:① 只看第一条 error 和 `help:` 提示 → ② `rustc --explain E0xxx` → ③ 缩成最小复现(可贴到 play.rust-lang.org)→ ④ 还不行,带着最小复现和你的理解来问。

**每周固定节奏**:周一至周四学新内容 → 周五做「不看笔记」的练习 → 周六做项目 → 周日复盘与补欠账。

---

## 1. 现状诊断

### 1.1 你已经掌握的(37 个文件的地图)

| 阶段 | 文件 | 内容 | 评估 |
|---|---|---|---|
| 基础语法 | 1–9 | hello world、变量与类型、const/static、遮蔽、字符串、流程控制、循环、函数、所有权 | 扎实 |
| 数据与结构 | 10–14 | 引用与借用、切片、结构体及其所有权/引用 | 扎实 |
| 输入输出与枚举 | 15–19 | 输入输出、枚举、`Option`、`Result`、自定义错误(含练习) | 扎实 |
| 集合 | 20–23 | `Vec`、`HashMap`、`HashSet`、`BTreeMap` | 扎实 |
| 抽象能力 | 24–30 | 模式匹配进阶、模块、多文件拆分、泛型、`Trait`、常用标准库 trait(Clone/Copy/PartialEq/PartialOrd/Ord/Default/From-Into)、生命周期 | 概念已覆盖,需要靠项目巩固 |
| 工程与函数式 | 31–37 | 文件读写、`HashMap::entry`、闭包(Fn/FnMut/FnOnce)、迭代器、serde 序列化、错误处理进阶(`Box<dyn Error>`)、智能指针(Box/Deref/Drop/Rc/RefCell/Cell/Weak) | 刚学完,是下一阶段的地基 |

从文件修改时间看,你从 12/4 到 12/14 大约推进了 20 多个专题文件,速度很快。接下来的重点要从「读懂、敲一遍」转向「不看笔记也能独立写出来」,所以后面每周都有默写和项目环节。

### 1.2 在这 37 个文件里还没出现的内容(缺口)

| 缺口 | 说明 | 计划安排 |
|---|---|---|
| 并发 | 没有 `thread`、`mpsc`、`Arc`、`Mutex` | Week 2–3 |
| async / tokio | 没有任何异步代码 | Week 5–6 |
| 测试 | 没有 `#[test]`、集成测试 | Week 1 |
| thiserror / anyhow | `thiserror` 只在 36 的文件标题里出现,正文没有用法 | Week 1 |
| trait object 的进阶用法 | 只有 `&dyn Trait` 的入门例子,没有 `Box<dyn Fn>` 回调、对象安全 | Week 4 |
| 依赖管理与工程化 | workspace、features、clippy 习惯 | Week 1 |
| 宏、unsafe、FFI | `unsafe` 只在 `_3_const与static` 里碰过一次 | Week 14 |
| Web / 数据库 / Redis 的 Rust 生态 | 你在 Python 里已经熟,Rust 里还没碰 | Week 8–11 |

### 1.3 读代码时发现的两处小问题(建议 Week 1 顺手验证)

1. **`_35_序列化和反序列化.rs` 的 `one_2`**:反序列化用的结构体字段叫 `_name / _age / _score`,但 JSON 里的键是 `name / age / score`。serde 默认按字段名匹配,按我对 serde 行为的理解,这里会因为 `missing field "_name"` 而 panic(我没有实际运行,你跑一下确认)。修法:去掉下划线并加 `#[allow(dead_code)]`,或者保留下划线并写 `#[serde(rename = "name")]`。这正好是学 serde 属性(`rename` / `default` / `skip_serializing_if`)的好切入点。
2. **`_37_智能指针.rs`** 里有一个没用到的 `use std::ffi::c_long;`(多半是 IDE 自动导入的)。以后每天收尾跑一次 `cargo clippy`,这类问题会被自动抓出来。

---

## 2. 总路线图

### 2.1 总览

| 周 | 日期 | 主题 | 项目产出 | 类型 |
|---|---|---|---|---|
| W1 | 12/14–12/20 | 巩固 + 错误处理 + Cargo 工程化 + 测试 | `student_manager` v2 | ★ 必修 |
| W2 | 12/21–12/27 | 并发(一):线程与消息传递 | 多线程文件统计工具 | ★ 必修 |
| W3 | 12/28–1/3 | 并发(二):共享状态 | 线程池 + 简易 HTTP 服务器 | ★ 必修 |
| W4 | 1/4–1/10 | 类型系统与 trait 进阶 | 表达式解析器 / JSON 解析器 | 选修(推荐) |
| W5 | 1/11–1/17 | async 基础 + tokio | 跟做 tokio 官方教程(mini-redis 前半) | ★ 必修 |
| W6 | 1/18–1/24 | async 进阶 + 网络编程 | TCP 聊天室 `chat_server` | ★ 必修 |
| W7 | 1/25–1/31 | 缓冲周 + 复盘 + 发布 README | Rust 学习仓库上 GitHub | ★ 必修(留给期末/作业) |
| W8 | 2/1–2/7 | axum 入门 | 学生管理 REST API(内存版) | ★ 必修 |
| W9 | 2/8–2/14 | 数据层:sqlx + Redis + 配置 | REST API 接入 MySQL + Redis 缓存 | ★ 必修 |
| W10 | 2/15–2/21 | 实战 A:文件管理网站后端(上) | `netdisk_rs` 上传/下载/磁盘/日志 | ★ 必修 |
| W11 | 2/22–2/28 | 实战 A:文件管理网站后端(下) | 认证、限流、测试、Docker、对比压测 | ★ 必修 |
| W12 | 3/1–3/7 | 与 Python 联动:PyO3 + maturin | Rust 实现的布隆过滤器 Python 扩展 | 选修 |
| W13 | 3/8–3/14 | 综合项目:迷你 Redis(上) | RESP 协议 + 命令 + 过期 | 选修 |
| W14 | 3/15–3/21 | 综合项目:迷你 Redis(下)+ 宏/unsafe 入门 | AOF 持久化 + 压测 + 发布 | 选修 |

### 2.2 为什么是这个顺序

- **先并发,再 async**:`Send / Sync`、`Arc`、`Mutex`、`move` 闭包、`Box<dyn FnOnce + Send>` 是 tokio 的前置知识。跳过并发直接学 tokio,会在编译报错上卡很久。
- **先 tokio,再 axum**:axum 的 handler、State、中间件全建立在 async 和 tower 之上。
- **Web 实战选你自己已有的项目**:你的文件管理网站(Vue3 + FastAPI)和 Redis 练习系列,是现成的、你完全熟悉业务的题目,可以把全部精力放在「Rust 怎么写」上,不用再想需求。
- **宏 / unsafe 放最后**:日常业务几乎用不到,学早了没有场景。
- **时间不够时**:只保留 ★ 必修线。W4 可以拆成零散的补课穿插到其他周。

### 2.3 如果你同时还在学 C++

建议这 14 周里 C++ 只保留算法/STL 的日常手感(每周 2–3 题),不要再开新的 C++ 专题。两门语言的新概念同时推进,各自的进度都会被拖慢。

---

## 3. 目录与工程结构建议

你之前想把 `E:\RustProject` 整理成带 `Study` 文件夹的结构,建议直接做成一个 Cargo workspace:

```text
E:\RustProject\
├─ Cargo.toml                  # [workspace] members = ["Study", "Projects/*"]
├─ Study\                      # 你现有的 37 个练习
│  ├─ Cargo.toml
│  └─ src\bin\_1_hello_world.rs ... _37_智能指针.rs  (继续往后编 _38_)
└─ Projects\
   ├─ student_manager\         # W1
   ├─ file_stats\              # W2
   ├─ thread_pool\             # W3
   ├─ expr_parser\             # W4
   ├─ chat_server\             # W6
   ├─ student_api\             # W8-9
   ├─ netdisk_rs\              # W10-11
   └─ mini_redis_rs\           # W13-14
```

注意:
- PyO3 项目(W12 的 `py_bloom`)建议放在 workspace 之外(例如 `E:\RustProject\Extra\py_bloom`),由 maturin 单独构建,避免和 workspace 的构建互相干扰。
- 根目录的 workspace 让所有项目共享一个 `target` 目录和 `Cargo.lock`,省磁盘也省编译时间。
- 想在 Linux 目标下验证(部署服务器、Docker 都是 Linux),可以用你已经装好的 WSL Ubuntu 跑 `cargo build --release` 和 `cargo test`。

---

## 4. 每周详细计划

### Week 1(12/14–12/20)· 巩固 + 错误处理 + 工程化 + 测试 ★

**目标**:把智能指针吃透,把 `thiserror/anyhow`、Cargo 工程和测试补齐,并用 serde 重写你的学生管理程序。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 12/14 | 复盘 37 智能指针:画一张选择表——Box / Rc / RefCell / Cell / Weak 分别「谁拥有数据、能不能共享、能不能在运行时改」 | 一张对比表 |
| 周二 12/15 | 智能指针练习:① 用 `Rc<RefCell<…>>` + `Weak` 写带父子关系的树(`add_child`、打印从根到当前节点的路径、`depth`);② 用 `Box` 写单向链表(`push/pop/reverse`) | `_38_智能指针练习.rs` |
| 周三 12/16 | `thiserror`:把 `_19_自定义错误` 改成 `#[derive(Error)]` + `#[error("…")]` + `#[from]`,对比手写 `Display / From`;再学 `anyhow`(`Result`、`Context`、`bail!`),搞清楚「库用 thiserror、应用层用 anyhow」的分工 | `_39_thiserror与anyhow.rs` |
| 周四 12/17 | Cargo 工程化:workspace、`[dependencies]` 与 `[dev-dependencies]`、features、`cargo add / remove / tree`、`cargo fmt / clippy / doc`;按第 3 节重构 `E:\RustProject`;清掉所有 clippy 警告;顺手验证 1.3 里的 serde 问题 | 新目录结构 + 0 警告 |
| 周五 12/18 | 测试:`#[cfg(test)] mod tests`、`#[test]`、`assert_eq! / assert!`、`#[should_panic]`、返回 `Result` 的测试、`tests/` 集成测试、文档测试、`cargo test -- --nocapture` | `_40_测试.rs` |
| 周六 12/19 | 项目 `student_manager` v2(见下) | 可运行的程序 + ≥10 个测试 |
| 周日 12/20 | 复盘 + 补欠账;把本周最易错的点整理成 5 条 | 复盘笔记 |

**项目 `student_manager` v2**(重写你现有的学生管理程序)
- 数据:`HashMap<String, Student>`,字段 name / age / score / teacher / class
- 用 `serde + serde_json` 读写 `student.json`(取代之前手动拼文本)
- 用 `thiserror` 定义 `StudentError`(文件不存在、JSON 损坏、学生已存在、学生不存在、字段非法)
- 用 `clap`(derive)做子命令:`add / list / find / delete / stats`
- 用 `entry` API 处理「存在则更新、不存在则插入」

**验收**
- [ ] `cargo clippy` 零警告
- [ ] JSON 文件缺失、为空、损坏三种情况都有清晰的中文错误提示,不 panic
- [ ] 至少 10 个单元/集成测试,`cargo test` 全过
- [ ] 能不看笔记说清:`Rc` 为什么不能跨线程、`RefCell` 为什么可能 panic、`Weak` 解决什么

**自测**:① `Rc<RefCell<T>>` 违反借用规则时是编译错误还是运行时 panic?为什么? ② 两个 `Rc` 互相引用会怎样? ③ `thiserror` 和 `anyhow` 分别适合什么场景?

---

### Week 2(12/21–12/27)· 并发(一):线程与消息传递 ★

**目标**:会用 `std::thread` 和 `mpsc`,理解为什么 Rust 的线程需要 `move`。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 12/21 | `thread::spawn`、`JoinHandle::join`(返回 `Result`,`Err` 是线程的 panic)、为什么需要 `move` 闭包(联系 33 闭包)、主线程提前结束会怎样 | `_41_线程基础.rs` |
| 周二 12/22 | `thread::scope`(作用域线程,可以借用局部变量)、`thread::Builder`、线程命名;用作用域线程把一个 `Vec` 分块并行求和 | `_42_作用域线程.rs` |
| 周三 12/23 | `mpsc::channel`:`Sender / Receiver`、`send` 会移动所有权、`recv / try_recv / recv_timeout`、把 `rx` 当迭代器、`tx.clone()` 做多生产者 | `_43_通道.rs` |
| 周四 12/24 | `sync_channel`(有界通道与背压)、用通道搭「读取 → 处理 → 汇总」三段流水线 | `_44_流水线.rs` |
| 周五 12/25 | 练习(不看笔记):多线程词频统计——多个文本分给多个线程,各自统计,通过通道汇总进一个 `HashMap`;用 `Instant` 对比单线程耗时;用 `--release` 跑一遍 | `_45_词频统计.rs` |
| 周六 12/26 | 项目 `file_stats`(见下) | 可运行工具 |
| 周日 12/27 | 复盘;和 Python 对照:`threading` / `queue.Queue` / GIL 与 Rust 线程的区别 | 对照笔记 |

**项目 `file_stats`**:递归遍历一个目录,多线程统计每个文件的大小、行数、SHA-256(用 `sha2` crate),结果通过通道汇总,最后输出按大小排序的前 20 项和总计。目录遍历可以用 `walkdir`。

**验收**
- [ ] 线程数可以通过命令行参数调整
- [ ] 能解释:为什么 `thread::spawn` 的闭包需要 `'static`,而 `thread::scope` 不需要
- [ ] `--release` 下比单线程明显更快(记录一次耗时对比)

**自测**:① `tx.send(x)` 之后还能用 `x` 吗? ② `join()` 返回的 `Err` 是什么? ③ `thread::scope` 解决了 `spawn` 的什么限制?

---

### Week 3(12/28–1/3)· 并发(二):共享状态 ★

**目标**:`Arc<Mutex<T>>`、`RwLock`、原子类型、`Send/Sync`,并做出线程池。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 12/28 | `Mutex<T>`:`lock()` 返回 `MutexGuard`、离开作用域自动释放、锁中毒(poison);`Arc<Mutex<i32>>` 计数器;对比 `Rc`——为什么 `Rc` 不能跨线程 | `_46_Mutex.rs` |
| 周二 12/29 | `RwLock`、`Condvar`(等待条件)、`OnceLock` / `LazyLock`(全局只初始化一次) | `_47_RwLock与Condvar.rs` |
| 周三 12/30 | 原子类型:`AtomicUsize / AtomicBool`、`fetch_add`、`compare_exchange`;内存序先只用 `SeqCst`,知道 `Relaxed` 存在即可 | `_48_原子类型.rs` |
| 周四 12/31 | `Send / Sync` 的含义;读懂「`Rc<…>` cannot be sent between threads safely」这类报错;死锁的成因(锁顺序)和规避;不要在持锁时做 IO 或长计算 | `_49_Send与Sync.rs` + 报错笔记 |
| 周五 1/1 | 练习:① 银行转账模拟(多线程 + `Arc<Mutex<Account>>`,按账户 id 排序加锁避免死锁);② 用 `RwLock` 写一个读多写少的带 TTL 的内存缓存 | `_50_转账与缓存.rs` |
| 周六 1/2 | 项目 `thread_pool`(见下) | 线程池 + 服务器 |
| 周日 1/3 | 复盘 | 复盘笔记 |

**项目 `thread_pool`**(Rust Book 终章项目的做法)
- `ThreadPool::new(n)`、`execute(job)`;`Job = Box<dyn FnOnce() + Send + 'static>`
- 共享接收端:`Arc<Mutex<Receiver<Job>>>`
- 实现 `Drop`,让线程池析构时优雅关闭所有 worker
- 用它搭一个同步 HTTP 服务器(`std::net::TcpListener`),返回静态页面,用 `oha` 或 `ab` 压一下

**验收**
- [ ] 线程池析构时所有线程都正常退出,没有挂死
- [ ] 能画出 `Arc<Mutex<Receiver<Job>>>` 每一层的作用
- [ ] 能说清 Rust 的 `Mutex<T>` 和 Python 的 `threading.Lock` 的区别(Rust 的锁包着数据本身)

**自测**:① `Arc` 和 `Rc` 的区别? ② 持锁的线程 panic 了会怎样? ③ 为什么 `MutexGuard` 不应该长时间持有?

---

### Week 4(1/4–1/10)· 类型系统与 trait 进阶(选修,推荐)

**目标**:写出更地道、更可复用的 Rust 代码;为后面读 axum / tokio 的签名打底。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 1/4 | trait object 深入:`Box<dyn Trait>`、`&dyn Trait`、对象安全规则、`Vec<Box<dyn Shape>>`、`HashMap<String, Box<dyn Fn(i32) -> i32>>` 存回调;静态分发 vs 动态分发的取舍 | `_51_trait对象.rs` |
| 周二 1/5 | 泛型进阶:关联类型(理解 `Iterator::Item`)、`where` 子句、`impl Trait` 作参数与返回值、默认泛型参数、运算符重载(`Add / Mul / Neg / Index`) | `_52_泛型进阶.rs` |
| 周三 1/6 | 补全常用 trait:手写 `Display / Debug`、`TryFrom`、`FromStr`(让 `"…".parse::<MyType>()` 可用)、`AsRef / Borrow`、给自己的容器实现 `IntoIterator`(支持 `T`、`&T`、`&mut T`) | `_53_更多trait.rs` |
| 周四 1/7 | 生命周期实战:结构体持有引用(`struct Parser<'a>`)、迭代器返回引用、常见报错套路;`Cow<str>` 的使用场景 | `_54_生命周期实战.rs` |
| 周五 1/8 | 四个小模式,每个 30 行左右:newtype、Builder、类型状态(typestate)、RAII Guard(联系 `Drop`) | `_55_设计模式.rs` |
| 周六 1/9 | 项目 `expr_parser`(见下) | 解析器 |
| 周日 1/10 | 复盘;用 Rustlings 查漏(generics / traits / lifetimes 对应章节) | — |

**项目 `expr_parser`**:支持四则运算、括号、变量赋值的表达式计算器。`Lexer<'a>`(持有 `&'a str`)→ 递归下降 `Parser` → `enum Expr`(递归部分用 `Box`)→ 求值,错误统一为 `ParseError`(`thiserror`)。加分项:再实现一个 JSON 值解析器(`enum Json`)。

**验收**
- [ ] 至少 15 个测试,含错误输入(未闭合括号、除零、未知变量)
- [ ] `Lexer` 不复制字符串(用引用/切片)

**自测**:① 什么情况下 trait 不是对象安全? ② 关联类型和泛型参数怎么选? ③ `Cow` 解决什么问题?

---

### Week 5(1/11–1/17)· async 基础 + tokio ★

**目标**:理解 Rust 的 Future 模型,熟练使用 tokio 基础原语。你已经熟悉 Python asyncio,下面这张对照表是学习主线。

| asyncio | tokio |
|---|---|
| `asyncio.run(main())` | `#[tokio::main]` |
| `asyncio.create_task` | `tokio::spawn` |
| `asyncio.gather` | `tokio::join!` / `try_join!` / `JoinSet` |
| `asyncio.wait_for` | `tokio::time::timeout` |
| `asyncio.sleep` | `tokio::time::sleep` |
| `asyncio.Queue` | `tokio::sync::mpsc` |
| `asyncio.Lock` | `tokio::sync::Mutex` |
| `asyncio.Semaphore` | `tokio::sync::Semaphore` |
| `asyncio.Event` | `tokio::sync::Notify` |
| `loop.run_in_executor` | `tokio::task::spawn_blocking` |

主要差异:Rust 的 Future 本身是惰性的,不 `.await` 或不 `spawn` 就不会执行;取消不是抛 `CancelledError`,而是直接 drop 掉 Future;`tokio::spawn` 要求 Future 是 `Send + 'static`——这就是 Week 2–3 打的地基。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 1/11 | Future 概念;`async fn` 与 `async` 块返回 `impl Future`;为什么标准库不自带运行时;`Cargo.toml` 加 tokio(学习期用 `features = ["full"]`);`#[tokio::main]` | `_56_async入门.rs` |
| 周二 1/12 | `tokio::spawn` + `JoinHandle`;`join!` / `try_join!`;`move` 与 `'static` 的要求 | `_57_spawn与join.rs` |
| 周三 1/13 | `select!`、`timeout`、`sleep`、`interval`;取消语义(drop 即取消)与 cancel safety 的初步认识 | `_58_select与超时.rs` |
| 周四 1/14 | `tokio::sync`:`Mutex` 与 `std::sync::Mutex` 怎么选(跨 `.await` 持锁用哪个)、`mpsc`、`oneshot` | `_59_tokio同步原语.rs` |
| 周五 1/15 | 练习:同时跑 N 个模拟任务(随机 sleep),每个带超时,用 `Semaphore` 限制最大并发数,汇总成功/超时/失败数 | `_60_并发任务调度.rs` |
| 周六 1/16 | 项目:跟着 tokio 官方教程(Tokio Tutorial)做前半部分——mini-redis 的客户端与基于 `Arc<Mutex<HashMap>>` 的共享状态 | 跟做代码 |
| 周日 1/17 | 复盘;把上面的对照表补上你自己踩过的坑 | asyncio↔tokio 笔记 |

**验收**
- [ ] 不看笔记,能写出「并发跑 N 个任务 + 超时 + 限制并发度」
- [ ] 能解释:为什么 `std::sync::MutexGuard` 不能跨 `.await`

**自测**:① Future 不 `.await` 会发生什么? ② `select!` 里没被选中的分支会怎样? ③ 什么时候该用 `spawn_blocking`?

---

### Week 6(1/18–1/24)· async 进阶 + 网络编程 ★

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 1/18 | `TcpListener / TcpStream`、`AsyncReadExt / AsyncWriteExt`;写一个 echo 服务器 | `_61_echo.rs` |
| 周二 1/19 | 帧边界问题:按行(`BufReader::lines`)、长度前缀;了解 `tokio_util::codec` | `_62_帧协议.rs` |
| 周三 1/20 | `broadcast`(一对多广播)、`watch`(最新值订阅) | `_63_广播.rs` |
| 周四 1/21 | 优雅关闭:`tokio::signal::ctrl_c`、`CancellationToken`(tokio-util)、`JoinSet` 统一回收任务 | `_64_优雅关闭.rs` |
| 周五 1/22 | `spawn_blocking`(文件/CPU 密集任务);trait 里的 `async fn`(已稳定);常见的 `Send` 相关报错套路 | `_65_阻塞与报错.rs` |
| 周六 1/23 | 项目 `chat_server`(见下) | 聊天室 |
| 周日 1/24 | 复盘 | 复盘笔记 |

**项目 `chat_server`**:TCP 聊天室。功能:设置昵称、群聊广播、`/w 昵称 内容` 私聊、`/list` 在线列表、断线清理、Ctrl+C 优雅退出。用你熟悉的 Python asyncio 写一个压测客户端(几百个连接)来测试它。

**验收**
- [ ] 100+ 连接同时在线不崩,断开后在线列表即时更新
- [ ] Ctrl+C 后所有连接任务都被回收,进程正常退出
- [ ] 能说清:TCP 是字节流,为什么必须自己定义帧边界

**自测**:① 为什么要处理「粘包/半包」? ② `CancellationToken` 比直接 `abort()` 好在哪? ③ 广播通道里接收者太慢会发生什么(`Lagged`)?

---

### Week 7(1/25–1/31)· 缓冲周 + 复盘 + 发布 ★

这一周刻意留空,给期末复习和课程作业留时间。有空再做下面的事:

- [ ] 补完前 6 周所有没做完的项目验收项
- [ ] 不看笔记,重写 3 个你自己觉得最薄弱的练习(推荐:线程池、`select!` 超时任务、`Rc<RefCell>` 树)
- [ ] 用 Rustlings 把全部练习过一遍,标出做得慢的章节
- [ ] 给你的 Rust 学习仓库写 `README.md`(风格参考你的 C-Study 仓库:学习路线、目录结构、每章一句话总结、运行方式),推到 GitHub
- [ ] **决策检查点 1**:用三五句话写下目前对「Python + Rust」和「Python + C++」的真实感受——哪个让你更想继续写、哪个报错更让你崩溃、哪个更贴近你想做的项目。这不是要现在定论,是给 W11、W12 的对比数据留一个起点

---

### Week 8(2/1–2/7)· axum 入门 ★

> 版本提示:我能查到的最新稳定版是 axum 0.8.x。0.8 起路径参数写法是 `/{id}`(旧版是 `/:id`),网上很多旧教程还是旧写法。以你 `cargo add` 装到的版本的 docs.rs 文档为准,示例优先看官方仓库的 `examples/` 目录。

| FastAPI | axum |
|---|---|
| `@app.get("/x")` | `Router::new().route("/x", get(handler))` |
| `Depends(...)` | 提取器(`FromRequestParts`)/ `State` |
| Pydantic 模型 | `#[derive(Serialize, Deserialize)]` + `Json<T>`(校验可用 `validator`) |
| `HTTPException` | 自定义 `AppError` 实现 `IntoResponse` |
| middleware | tower `Layer`(`tower-http`:CORS、Trace、限制 body 大小) |
| lifespan | `main` 里启动前初始化 + `with_graceful_shutdown` |
| `app.state` | `State<Arc<AppState>>` |
| `BackgroundTasks` | `tokio::spawn` |
| uvicorn | `axum::serve` + tokio |

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 2/1 | Hello axum:`Router`、handler、`axum::serve`;`get/post/put/delete`;路径参数、`Query` | `student_api` 骨架 |
| 周二 2/2 | 提取器:`Path / Query / Json / State / Form / Multipart / HeaderMap`;提取器的顺序(消费请求体的必须放最后);返回值 `IntoResponse`、`StatusCode` | 完整 CRUD handler |
| 周三 2/3 | 共享状态:`State<Arc<AppState>>`(内存版 `RwLock<HashMap>`),对比 `Extension` | 内存版 CRUD |
| 周四 2/4 | 错误处理:`AppError` + `IntoResponse` + `?`;统一 JSON 错误格式(对应 FastAPI 的 `HTTPException`) | `error.rs` |
| 周五 2/5 | 中间件:`tower-http` 的 `TraceLayer`、`CorsLayer`、`DefaultBodyLimit`(axum 默认请求体限制较小,上传大文件必须调整,和你 nginx 的 `client_max_body_size` 要配套);`tracing` + `tracing-subscriber` 结构化日志 | 日志 + CORS |
| 周六 2/6 | 项目 `student_api`:把 W1 的 `Student` 复用起来,做成 REST API(增删改查 + 按班级/教师筛选 + 统计),内存存储 | REST API |
| 周日 2/7 | 复盘;补全 FastAPI↔axum 对照表 | 笔记 |

**验收**
- [ ] 所有接口返回统一的 JSON 结构(成功与错误)
- [ ] 能用 `curl` / 你现有的 Vue 前端调通
- [ ] 能解释:提取器为什么有顺序要求

---

### Week 9(2/8–2/14)· 数据层:sqlx + Redis + 配置 ★

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 2/8 | `sqlx` 基础:`MySqlPool`、`query / query_as / FromRow`、参数绑定(防注入)、`fetch_one / fetch_all / fetch_optional`、事务。先用运行时版 `query_as`,不急着上编译期检查宏 | `student` 表 CRUD |
| 周二 2/9 | 迁移(`sqlx-cli` 的 migrations,或沿用你熟悉的手写 `schema.sql`)、连接池配置、`chrono` 与 `DATETIME` 的对应 | 迁移脚本 |
| 周三 2/10 | `redis` crate(redis-rs):`ConnectionManager`(需要打开对应 feature)、`SET … EX`、`HSET`、pipeline;对照你 Python 练习系列里的 String/Hash/List/Set/ZSet;用 Rust 复现「验证码:60 秒冷却 + 5 分钟 TTL」 | `redis_demo` |
| 周四 2/11 | 缓存模式的 Rust 版:Cache-Aside、穿透(空值缓存 / 布隆)、击穿(互斥锁)、雪崩(TTL 加随机抖动);写一个泛型的 `get_or_load(key, ttl, loader)`(涉及泛型、闭包、async,是很好的综合练习) | `cache.rs` |
| 周五 2/12 | 配置与启动:`dotenvy` + `serde` 读取 `.env`(对标你的 `keys.env`)、`tracing` 日志级别、启动时建池、优雅关闭时释放 | `config.rs` |
| 周六 2/13 | 项目:`student_api` 接入 MySQL + Redis 缓存;用 `tower::ServiceExt::oneshot` 写不起真实端口的集成测试 | 带缓存的 REST API |
| 周日 2/14 | 复盘 | 笔记 |

**验收**
- [ ] 所有 SQL 都是参数绑定,没有字符串拼接
- [ ] 缓存命中/未命中、空值缓存、TTL 抖动都有对应测试
- [ ] 至少 8 个 API 集成测试

---

### Week 10(2/15–2/21)· 实战 A:文件管理网站后端(上)★

**目标**:用 Rust(axum)重写你个人网站的后端,保持接口与现有 Vue3 前端完全兼容,前端一行不改。功能:任意格式文件上传/下载、服务器磁盘剩余空间、上传/下载日志(`dis_log`:id、operation、time、ip、system)。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 2/15 | 把现有 FastAPI 后端的接口梳理成契约文档(路径、方法、参数、返回 JSON);建 `netdisk_rs` 骨架、配置、日志、数据库连接 | `API_CONTRACT.md` + 骨架 |
| 周二 2/16 | 上传:`Multipart` 流式写盘(不要把整个文件读进内存);文件名安全处理(防 `` 路径穿越、重名处理);放开并设置合理的 body 限制 | 上传接口 |
| 周三 2/17 | 下载:流式响应(`ReaderStream` + `Body::from_stream`);`Content-Disposition` 对中文文件名的处理(`filename*=UTF-8''…`);了解 Range 请求(断点续传) | 下载接口 |
| 周四 2/18 | 磁盘剩余空间(`sysinfo` 的 `Disks`)、文件列表、删除 | 磁盘/列表接口 |
| 周五 2/19 | 日志写入 `dis_log`:获取真实 IP(部署在 nginx 后要读 `X-Forwarded-For`,开发时用 `ConnectInfo`)、从 User-Agent 判断操作系统、日志写库放进 `tokio::spawn` 不阻塞响应、未知值写占位字符串 | 日志模块 |
| 周六 2/20 | 联调:把 Vue 前端指向 Rust 后端,逐个对齐差异 | 前后端跑通 |
| 周日 2/21 | 复盘 | 笔记 |

**验收**
- [ ] 上传 1GB 文件时内存占用保持平稳(流式)
- [ ] 中文文件名上传、下载、浏览器显示都正常
- [ ] Vue 前端不改代码即可使用

---

### Week 11(2/22–2/28)· 实战 A:文件管理网站后端(下)★

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 2/22 | 认证:`argon2` 密码哈希、`jsonwebtoken` 的 access + refresh token(你在二手平台做过这套思路,这次用 Rust 实现;注意中间件里怎么把当前用户注入请求) | 登录/刷新接口 |
| 周二 2/23 | Redis 限流与登录失败锁定:`INCR + EXPIRE`,以及用 Lua 脚本保证原子性;对照你在二手平台写过的限流器 | 限流中间件 |
| 周三 2/24 | 测试:单元 + 集成,覆盖上传/下载/鉴权/限流的正反例 | 测试套件 |
| 周四 2/25 | 压测与对比:用 `oha`(`cargo install oha`)压 Rust 版和原 FastAPI 版(同机器、同接口、同数据量),记录 QPS、P99 延迟、内存 | 对比表 |
| 周五 2/26 | 部署:多阶段 Dockerfile(builder 编译 → 精简运行镜像)、`docker-compose` 接入 MySQL 和 Redis;在 WSL/Linux 下 `cargo build --release` 验证 | Docker 化 |
| 周六 2/27 | nginx 反代联调(`/api` 代理到 axum)、写 README、发布 GitHub | 可展示项目 |
| 周日 2/28 | 复盘 + **决策检查点 2**:结合对比压测数据、开发体验,更新对「Python + Rust / C++」的判断 | 决策笔记 |

**验收**
- [ ] 一条命令 `docker compose up` 起全套
- [ ] 有一张 Rust vs FastAPI 的实测对比表(QPS / 延迟 / 内存)
- [ ] README 含架构图、运行方式、接口说明

---

### Week 12(3/1–3/7)· 与 Python 联动:PyO3 + maturin(选修)

**目标**:用 Rust 写 Python 扩展模块,验证「Python 做业务、Rust 做热点」的组合是否适合你。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 3/1 | `maturin new` / `maturin develop`;`#[pyfunction]`、`#[pymodule]`;在 Python 里 `import`;int / str / list / dict 的类型转换 | 第一个扩展模块 |
| 周二 3/2 | `#[pyclass]` + `#[pymethods]` 暴露结构体;把 Rust 的错误转换成 Python 异常(`PyErr`) | 自定义类 |
| 周三 3/3 | GIL 与释放 GIL 并行计算(`py.allow_threads`,新版本里改名为 `detach`,以你装到的版本文档为准);配合 `rayon` 做数据并行 | 并行函数 |
| 周四 3/4 | 实现布隆过滤器:位数组 + 多个哈希函数,提供 `add / contains / 保存 / 加载`;暴露为 Python 类 | `py_bloom` |
| 周五 3/5 | 基准测试:对比你在 Redis 练习里用过的 `pybloom_live`(百万级元素),Python 侧用 `timeit`,Rust 侧用 `criterion` | 基准报告 |
| 周六 3/6 | 在实验分支里替换二手平台启动时的布隆过滤器加载流程;`maturin build --release` 打 wheel | 集成验证 |
| 周日 3/7 | 复盘 | 笔记 |

**验收**
- [ ] `pip install` wheel 后能在 FastAPI 项目里 `import` 使用
- [ ] 有一张「纯 Python vs Rust 扩展」的耗时对比

---

### Week 13(3/8–3/14)· 综合项目:迷你 Redis(上)(选修)

**目标**:用你的 Redis 知识反过来实现一个兼容 RESP 协议的迷你 Redis,真正的 `redis-cli` 和 `redis-py` 都能连上它。

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 3/8 | 读 RESP 规范(简单字符串 `+`、错误 `-`、整数 `:`、批量字符串 `$`、数组 `*`);设计 `enum Frame`;用 `bytes::BytesMut` 做增量解析(处理半包/粘包) | 协议解析器 |
| 周二 3/9 | Frame 序列化;命令解析:`PING / ECHO / SET / GET / DEL / EXISTS / EXPIRE / TTL / INCR` | 命令层 |
| 周三 3/10 | 存储引擎:先 `Arc<Mutex<HashMap>>`,再改成分片锁降低竞争;过期:惰性删除 + 后台定时清理(`tokio::time::interval`) | 存储层 |
| 周四 3/11 | 网络层:`TcpListener`、每连接一个任务、命令分发、优雅关闭;用 WSL 里的 `redis-cli` 和 Python 的 `redis-py` 连接验证 | 能跑的服务器 |
| 周五 3/12 | 持久化:AOF 追加写,fsync 策略(always / everysec),启动时回放;对照你 Python 持久化练习里学到的概念 | AOF |
| 周六 3/13 | 再加两种数据类型:Hash(`HSET / HGET / HDEL`)和 List(`LPUSH / RPUSH / LRANGE`) | 多类型 |
| 周日 3/14 | 复盘 | 笔记 |

---

### Week 14(3/15–3/21)· 综合项目:迷你 Redis(下)+ 宏 / unsafe 入门(选修)

| 日 | 内容 | 产出 |
|---|---|---|
| 周一 3/15 | 测试:协议单元测试 + 用 `redis-py` 做集成测试 + 与真 Redis 行为对照(同一批命令,对比返回值) | 测试套件 |
| 周二 3/16 | 性能:用 `redis-benchmark`(WSL)压测,对比官方 Redis;`flamegraph` 找热点;优化拷贝与批处理 | 性能报告 |
| 周三 3/17 | 三选一:Pub/Sub、只读主从复制、`SCAN` 命令 | 扩展功能 |
| 周四 3/18 | `macro_rules!` 基础(用宏减少命令解析的样板代码);`unsafe` 与 FFI 概览(读 Rustonomicon 开头部分,理解边界,不写业务 unsafe) | `_xx_宏与unsafe.rs` |
| 周五 3/19 | 文档:`cargo doc`、README(架构图、基准数据、已实现命令表) | 文档 |
| 周六 3/20 | 发布 GitHub;整理一份「14 周踩坑清单」 | 发布 |
| 周日 3/21 | 阶段总复盘 + 选下一阶段方向(见第 7 节) | 复盘 |

---

## 5. 贯穿全程的习惯

1. **每天收尾 `cargo fmt` + `cargo clippy`**,零警告再提交。
2. **每周五默写**:关掉笔记,独立重写本周最关键的一个例子。写不出来,说明下周一要先回头补。
3. **每个项目都有 README + 测试**,并推到 GitHub(延续你已有的仓库习惯)。
4. **只在 `cargo add` 时装最新版**,遇到 API 对不上,先查 docs.rs 上对应版本的文档;tokio、axum、sqlx、PyO3 这几个库更新较快,网上旧教程的写法可能已经过时。
5. **每周日写 5 行复盘**:本周学会了什么、最容易错的点、下周要补的点。
6. **报错是线索不是障碍**:Rust 的报错信息通常直接给出修法,先读完整条再动手。

---

## 6. 资源清单

| 用途 | 资源 |
|---|---|
| 主教材 | The Rust Programming Language:https://doc.rust-lang.org/book/ (中文版:https://kaisery.github.io/trpl-zh-cn/ ) |
| 中文系统教程 | Rust 语言圣经:https://course.rs |
| 示例驱动 | Rust By Example:https://doc.rust-lang.org/rust-by-example/ |
| 练习题 | Rustlings:https://github.com/rust-lang/rustlings ;Exercism 的 Rust 路线 |
| 并发进阶 | Rust Atomics and Locks(在线免费版):https://marabos.nl/atomics/ |
| async | Tokio Tutorial:https://tokio.rs/tokio/tutorial ;mini-redis 源码:https://github.com/tokio-rs/mini-redis |
| Web | axum 文档与示例:https://docs.rs/axum 、https://github.com/tokio-rs/axum/tree/main/examples |
| Python 联动 | PyO3 指南:https://pyo3.rs ;maturin:https://www.maturin.rs |
| 代码风格 | Rust API Guidelines:https://rust-lang.github.io/api-guidelines/ ;Effective Rust:https://www.lurklurk.org/effective-rust/ |
| 综合课程 | Comprehensive Rust(Google,有中文版):https://google.github.io/comprehensive-rust/zh-CN/ |
| 进阶视频 | Jon Gjengset 的「Crust of Rust」系列(YouTube) |

---

## 7. 14 周之后怎么走

完成后你会有:一个 Rust 学习仓库、一个线程池、一个 TCP 聊天室、一个完整的 axum 后端(带实测对比数据)、一个 Python 扩展,以及一个迷你 Redis。到时候可以按兴趣选一个方向深入:

| 方向 | 做什么 | 适合 |
|---|---|---|
| A. 后端深入 | gRPC(tonic)、消息队列、可观测性(metrics / tracing)、更大的 axum 项目 | 想把 Rust 用在服务端 |
| B. 系统与网络 | 自己写一个 HTTP/1.1 解析器、代理服务器、你的屏幕共享工具的 Rust 版(采集 + 编码 + 传输) | 想往底层和网络走 |
| C. Python + Rust 混合 | 把更多热点模块做成 PyO3 扩展,研究 `polars` 等项目的写法 | 想坚持 Python 为主、Rust 做加速 |
| D. 读源码 | 读 tokio、axum、redis-rs 的核心实现 | 想真正吃透语言 |

**决策检查点 3(W14 周日)**:把 W7、W11、W14 的三份笔记放在一起,再回答一次「长期语言组合选哪个」。有了两个完整项目和实测数据,这个判断会比现在可靠得多。
