//! 原子类型 : 原子类型允许多个线程在不使用 Mutex 的情况下，安全地读取和修改某些简单数据
//! AtomicUsize : 原子无符号整数
//! AtomicBool : 原子布尔值

/// 对于某些简单的数据类型多线程想要修改需要使用Mutex但是每次修改都需要获取锁、释放锁 原子类型可以更简单的完成
/// 原子操作 : 一个操作要么完整地执行，要么没有执行，不会被其他线程观察到执行到一半的状态
/// 原子性不代表整个程序的所有操作都自动安全。它只保证特定原子操作的安全性


mod one {
    use std::sync::Arc;
    /// AtomicUsize : 原子无符号整数
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::thread;

    fn one_1() {
        // 基本使用

        // 创建一个原子整数
        let counter = AtomicUsize::new(10);

        // 原子读取 : 以指定的内存序读取原子整数
        let value = counter.load(Ordering::SeqCst);
        println!("{value}");

        // 原子写入
        counter.store(20,Ordering::SeqCst); // 是设置新值 而不是增加值
        println!("{}",counter.load(Ordering::SeqCst));

        // 原子加法
        counter.fetch_add(5,Ordering::SeqCst); // 返回修改之前的值
        println!("{}",counter.load(Ordering::SeqCst));

        // 原子减法
        counter.fetch_sub(10,Ordering::SeqCst);  // 返回修改之前的值
        println!("{}",counter.load(Ordering::SeqCst));

    }

    fn one_2() {
        // 多线程共享

        let count = Arc::new(AtomicUsize::new(0));
        let mut handles = vec![];

        for _ in 0..10 {
            let count = Arc::clone(&count);

            let handle = thread::spawn(move || {
                // 原子加一
                count.fetch_add(1,Ordering::SeqCst);
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }
        let result = count.load(Ordering::SeqCst);
        println!("最终结果:{result}");
    }




    pub fn one_main() {
        one_1();
        one_2();
    }
}

mod two {
    use std::sync::Arc;
    // AtomicBool : 原子布尔类型
    use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
    use std::thread;
    use std::time::Duration;

    fn two_1() {
        // 基本使用

        // 创建一个初始值为 true 的原子布尔变量
        let running = AtomicBool::new(true);

        // 读取
        println!("{}",running.load(Ordering::SeqCst));

        // 修改
        running.store(false,Ordering::SeqCst);

        println!("{}",running.load(Ordering::SeqCst));

        // 替换值并且返回旧值
        let old_value = running.swap(true,Ordering::SeqCst);
        println!("旧值:{},新值:{}",old_value,running.load(Ordering::SeqCst));
    }

    fn two_2() {
        // 使用 AtomicBool 进行线程控制

        // 运行状态 初始值为true
        let running = Arc::new(AtomicBool::new(true));

        // 将Arc克隆给子线程
        let thread_running = Arc::clone(&running);

        let handle = thread::spawn(move || {
            let mut count = 0;

            // 只要running为true就继续工作
            while thread_running.load(Ordering::SeqCst) {
                count += 1;
                println!("后台线程正在运行:{count}");
                thread::sleep(Duration::from_millis(500));
            }
        });
        // 主线程
        thread::sleep(Duration::from_secs(2));
        println!("主线程准备停止后台线程");

        // 将运行状态修改为 false
        running.store(false,Ordering::SeqCst);

        handle.join().unwrap();
        println!("程序结束");
    }

    fn two_3() {
        // compare_exchange : 比较并交换
        // 先检查当前值是否等于预期值，如果相等，就修改为新值；如果不相等，就不修改。整个过程是原子的

        let count = AtomicBool::new(true);

        let result = count.compare_exchange(
            true, // 期望当前值为 true
            false, // 期望修改后为false
            Ordering::SeqCst, // 成功时使用 SeqCst
            Ordering::SeqCst // 失败时使用 SeqCst
        );
        println!("操作结果：{:?}", result);
        println!("当前值：{}", count.load(Ordering::SeqCst));



        // 操作失败的
        let count = AtomicUsize::new(10);
        let result = count.compare_exchange(
            100, // 当前值为10 但是期望为100 所以比较失败 不会修改数据 返回 Err(10) 表示实际观察到的值
            200,
            Ordering::SeqCst,
            Ordering::SeqCst,
        );
        println!("{:?}", result);
        println!("{}", count.load(Ordering::SeqCst));
    }

    fn two_4() {
        // 使用compare_exchange 实现只允许一个线程执行任务

        fn work() {
            println!("正在执行任务");
            thread::sleep(Duration::from_secs(3));
            println!("任务执行完毕");
        }

        // false表示任务还没有被领取
        let started = Arc::new(AtomicBool::new(false));
        let mut handles = vec![];

        for i in 0..5 {
            let started = Arc::clone(&started);

            let handle = thread::spawn(move || {
                // 尝试将 false修改为true
                let result = started.compare_exchange(
                    false,true,Ordering::SeqCst,Ordering::SeqCst
                );

                match result {
                    // 修改成功说明当前线程成功领取任务
                    Ok(_) => {
                        println!("线程:{i}获取执行权");
                        work();
                    }
                    Err(_) => {
                        println!("线程:{i}没有获取执行权");
                    }
                }
            });
            handles.push(handle);
        }
        for handle in handles {
            handle.join().unwrap();
        }
        // 只有一个线程能成功将 false修改为true
    }



    pub fn two_main() {
        two_1();
        two_2();
        two_3();
        two_4();
    }
}


/// Ordering::SeqCst : 内存序
/// 在多线程中 除了保证单个操作原子性还需要考虑 不同线程观察到多个原子操作的先后顺序
/// SeqCst 是顺序一致性 可以理解为 : 所有使用SeqCst的原子操作 都遵循一个全局一致的顺序
/// 不同线程观察到的这些原子操作顺序是一致的，并且每个线程自己的操作顺序不会被颠倒




fn main() {
    one::one_main();
    two::two_main();
}