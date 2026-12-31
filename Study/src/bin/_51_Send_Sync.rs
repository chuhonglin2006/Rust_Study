//! Send与Sync : 标记Trait : 没有任何方法 并且由编译器自动推导
//! Send : 一个值可以安全的转移到另一个线程
//! Sync : 值的共享引用 &T 可以安全的被多个线程使用
//! T:Sync 等价于 &T:Send


mod one {
    use std::thread;
    fn one_1() {
        // Send : 可以在线程之间转移所有权
        let number = 10;
        // 创建新线程
        let handle = thread::spawn(move || {
            // 通过 move 将number的所有权转移给新线程 因为 i32 实现了 Send Trait
            // move : 决定闭包如何捕获变量  Send : 决定当前捕获的值能不能安全转移到另一个线程
            println!("新线程中的number:{number}");
        });
        handle.join().unwrap();
    }

    fn one_2() {
        // Sync : 可以通过共享引用在线程之间访问
        // 如果一个类型 T 实现了 Sync 那么 &T 就可以安全的在线程之间传递

        let number = 100;

        thread::scope(|s| {
            s.spawn(|| {
                println!("线程A:{number}");
            });

            s.spawn(|| {
                println!("线程B:{number}");
            });
        });
        // i32 实现了Sync 那么就可以安全的发送到其它线程
    }
    pub fn one_main() {
        one_1();
        one_2();
    }
}

/// 死锁 : Send、Sync可以防止数据竞争 但是不会防止死锁
/// 死锁需要同时满足4个条件 : 互斥 持有并等待 不可抢占 循环等待




fn main() {
    one::one_main();
}