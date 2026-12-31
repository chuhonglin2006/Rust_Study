//! 银行转账模拟：多线程 + Arc<Mutex<Account>> + 按账户 id 排序加锁避免死锁

use std::sync::{Arc, Mutex}; // Arc：多个线程共同持有；Mutex：同一时刻只让一个线程修改
use std::thread;

/// 账户里“会变化”的数据，需要锁保护
struct Account {
    balance: i64, // 余额，单位：分。钱不要用浮点数，会有精度误差
}

/// 账户句柄：每个线程拿到的就是它
///
/// Clone 只复制 id，并让 Arc 的引用计数 +1，
/// 不会复制账户本身，所有克隆指向同一个账户。
#[derive(Clone)]
struct Handle {
    id: u64,                      // 创建后不变，放在锁外面，不加锁就能比较
    account: Arc<Mutex<Account>>, // 会变的数据放在锁里面
}

/// 转账可能出现的错误
#[derive(Debug)]
enum TransferError {
    InvalidAmount, // 金额不是正数
    SameAccount,   // 自己转给自己
    Insufficient,  // 余额不足
}

/// 从 from 向 to 转 amount 分。要么两边都改，要么都不改。
fn transfer(from: &Handle, to: &Handle, amount: i64) -> Result<(), TransferError> {
    // ---------- 第 0 步：加锁之前做不需要锁的检查 ----------
    // 负数金额相当于反向扣钱，必须拒绝
    if amount <= 0 {
        return Err(TransferError::InvalidAmount);
    }
    // 标准库的 Mutex 不可重入：同一线程锁两次会死锁或 panic
    if from.id == to.id {
        return Err(TransferError::SameAccount);
    }

    // ---------- 第 1 步：按 id 从小到大决定加锁顺序 ----------
    // 不管是 A→B 还是 B→A，first 永远是 id 小的那个
    let (first, second) = if from.id < to.id {
        (from, to)
    } else {
        (to, from)
    };

    // lock() 会阻塞到拿到锁为止，返回一个 MutexGuard（守卫）。
    // 守卫活着 = 锁被持有。
    // unwrap()：如果别的线程持锁时 panic 了，锁会“中毒”，这里直接 panic。
    let mut g1 = first.account.lock().unwrap();
    let mut g2 = second.account.lock().unwrap();

    // ---------- 第 2 步：把“先锁/后锁”对应回“转出/转入” ----------
    // 加锁顺序和转账方向是两回事，这里要换回来，否则钱会转反
    let (src, dst) = if from.id < to.id {
        (&mut g1, &mut g2)
    } else {
        (&mut g2, &mut g1)
    };

    // ---------- 第 3 步：两把锁都在手里，检查并修改 ----------
    // 检查和扣款之间别的线程插不进来，所以不会扣成负数
    if src.balance < amount {
        return Err(TransferError::Insufficient); // 提前返回也会自动解锁
    }
    src.balance -= amount;
    dst.balance += amount;

    Ok(())
    // 函数结束，g2、g1 被 drop，两把锁自动释放（RAII）
}

fn main() {
    const ACCOUNTS: u64 = 5; // 账户数
    const THREADS: usize = 8; // 线程数
    const ROUNDS: usize = 10_000; // 每个线程尝试转账次数
    const INITIAL: i64 = 1_000; // 每个账户初始余额

    // 创建账户，id 为 0..5，保证唯一
    let accounts: Vec<Handle> = (0..ACCOUNTS)
        .map(|id| Handle {
            id,
            account: Arc::new(Mutex::new(Account { balance: INITIAL })),
        })
        .collect();

    // 启动线程。map 是惰性的，collect() 时线程才真正被创建
    let workers: Vec<_> = (0..THREADS)
        .map(|t| {
            // 每个线程需要自己的一份句柄列表
            let accounts = accounts.clone();

            // move：把 accounts 和 t 的所有权交给新线程（这要求它们是 Send）
            thread::spawn(move || {
                let mut success = 0;
                for i in 0..ROUNDS {
                    // 用简单算式制造各种方向的转账（并非真随机）
                    let from = (t + i) % accounts.len();
                    let to = (t + i * 3 + 1) % accounts.len();

                    // 自转账、余额不足属于正常的业务失败，只统计成功次数
                    if transfer(&accounts[from], &accounts[to], 10).is_ok() {
                        success += 1;
                    }
                }
                success // 线程的返回值，由 join() 取回
            })
        })
        .collect();

    // join：等所有线程结束。不等的话，main 退出时子线程会被直接终止
    let total_success: usize = workers.into_iter().map(|w| w.join().unwrap()).sum();

    // 所有线程已结束，逐个加锁读余额（一次只持有一把锁，不会死锁）
    let mut total = 0;
    for h in &accounts {
        let balance = h.account.lock().unwrap().balance;
        println!("账户 {}: {}", h.id, balance);
        total += balance;
    }

    println!("成功转账次数: {total_success}");
    println!("总余额: {total}");

    // 不变量：转账只是搬钱，总额不能变
    assert_eq!(total, ACCOUNTS as i64 * INITIAL);
}