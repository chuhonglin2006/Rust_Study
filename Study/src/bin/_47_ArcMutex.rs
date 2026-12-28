//! Mutex 互斥锁
//! 作用 : 保护一份共享数据、保证同一个时间只有一个线程能获取这份数据的访问权、防止多个线程同时修改数据造成数据竞争

//! Arc 原子引用计数器
//! 作用 : 允许多个所有者共同拥有同一份数据 当一个所有者消失时引用计数减一当引用计数变成0时自动释放数据 支持多个线程安全地共享所有权


mod one {
    /// Mutex : Rust的Mutex<T>拥有数据 锁把数据包在里面 在安全代码中想要访问T必须经过这把锁
    use std::sync::{Arc, Mutex};
    use std::thread;
    use std::time::Duration;

    fn one_1() {
        // 创建一个互斥锁 内部存整数 10
        let count = Mutex::new(10);

        // count 没用 mut 但是在下面依然可以修改 这是使用了 内部可变性机制
        // Mutex 允许通过 lock() 获取受保护的数据可变访问权

        // 获取MutexGuard
        let mut num = count.lock().unwrap();
        // 读取内部数据
        println!("当前值:{}",*num);

        // .lock() 返回的不是内部的整数 而是 LockResult<MutexGuard<'_, T>>
        // 表示获取锁可能成功 也可能因为锁中毒失败

        // MutexGuard : 让你能够访问Mutex内部的数据 被销毁时自动释放锁 它实现了Deref和DerefMut trait

        // 修改Mutex内部数据
        *num += 1;
        println!("修改后的数据:{}",*num);
    }

    fn one_2() {
        // lock的等待机制
        let count = Arc::new(Mutex::new(10));

        let c1 = Arc::clone(&count);
        let h1 = thread::spawn(move || {
            let mut guard = c1.lock().unwrap();
            println!("线程1抢到锁:{}", *guard);
            thread::sleep(Duration::from_secs_f64(0.1)); // 持锁睡眠，让等待更明显
            *guard += 5;
            println!("线程1修改值:{}", *guard);
        });

        let c2 = Arc::clone(&count);
        let h2 = thread::spawn(move || {
            let mut guard = c2.lock().unwrap(); // 锁被占用时，阻塞在这里
            println!("线程2抢到锁:{}", *guard);
            thread::sleep(Duration::from_secs_f64(0.1));
            *guard += 5;
            println!("线程2修改值:{}", *guard);
        });
        h1.join().unwrap();
        h2.join().unwrap();
        println!("最终值:{}", *count.lock().unwrap());
        // 线程1先获取锁 此时线程2也执行抢锁 但是发现锁已经被1持有就会等待线程1释放锁 然后再次抢锁
        // lock() 是阻塞式获取锁
    }

    fn one_3() {
        // 离开作用域自动释放锁 : 获取锁时创建 MutexGuard，MutexGuard 被销毁时自动释放锁
        let count = Mutex::new(0);

        {
            // 进入作用域 获取锁
            let mut guard = count.lock().unwrap();
            *guard += 10;
            println!("内部作用域:{}",*guard);
        } // guard被销毁 自动释放锁

        // 此时可以重新获取锁
        let mut guard = count.lock().unwrap();
        *guard += 10;
        println!("作用域外部:{}", *guard);

        // 使用drop手动释放锁
        drop(guard);
        // 调用 drop(guard) 后，就不能再使用原来的 guard 了，因为它已经被移动并销毁
        println!("锁已经释放");

        // 此时可以重新获取锁
        let mut guard = count.lock().unwrap();
        *guard += 10;
        println!("最终结果:{}", *guard);

        // 锁的持有时间越短越好 耗时操作应该在锁外进行

        // 死锁 : 多个线程互相等待对方释放锁，结果所有线程都无法继续执行

        // 常见的预防方法
        // 1. 尽量减少同时持有多把锁的情况
        // 2. 多把锁按照固定顺序获取
        // 3. 不要在持有锁时执行耗时操作
        // 4. 避免在持有锁时调用可能再次获取同一把锁的函数
    }

    fn one_4() {
        // 锁中毒: 某个线程持有锁时发生了 panic
        let count = Mutex::new(0);

        let result = thread::scope(|s| {
            let handle = s.spawn(|| {
                let mut guard = count.lock().unwrap();

                // lock返回 Result<MutexGuard<T>, PoisonError<MutexGuard<T>>> 有两种状态
                // 获取锁成功 没有中毒	Ok(MutexGuard)  锁已经中毒 Err(PoisonError)

                // 有时候，我们确定即使之前发生了 panic，内部数据仍然可以继续使用
                // 那么可以使用 into_inner() 来处理

                *guard = 100;
                panic!("修改数据时发生错误!"); // 此时 guard 还活着，锁会中毒
            });
            handle.join()
        });

        println!("线程是否 panic:{}",result.is_err());

        match count.lock() {
            Ok(guard) => println!("正常获取锁:{guard}"),
            Err(poison_error) => {
                println!("锁中毒");
                let guard = poison_error.into_inner(); // 仍然可以拿到 guard
                println!("内部数据:{guard}"); // 100

                // 清除锁中毒的标记
                count.clear_poison();
            }
        };
        // 即使锁已经中毒，也可以取出其中的 MutexGuard，继续访问内部数据
    }


    pub fn one_main() {
        one_1();
        one_2();
        one_3();
        one_4();

    }
}

mod two {
    /// Arc : 原子引用计数器 让多个线程共同拥有同一份数据
    use std::sync::Arc;
    use std::thread;


    fn two_1() {
        // 基本使用

        // 创建一个Arc 里面存放String
        let name = Arc::new(String::from("Hello"));

        // 克隆Arc
        let name1 = Arc::clone(&name); // 创建了两个新的 Arc 指针，让它们共同指向同一份数据
        let name2 = Arc::clone(&name);

        println!("{name}");
        println!("{name1}");
        println!("{name2}");
    }

    fn tow_2() {
        // Arc的引用计数
        let a = Arc::new(10);
        println!("{}",Arc::strong_count(&a));
        let b = Arc::clone(&a);
        println!("{}",Arc::strong_count(&a));
        let c = Arc::clone(&a);
        println!("{}", Arc::strong_count(&a));
        drop(b);
        println!("{}", Arc::strong_count(&a));
        drop(c);
        println!("{}", Arc::strong_count(&a));
        // strong_count(&a) : 查看当前强引用的数量
        // drop : 提前释放一个Arc所有者 当最后一个强引用被销毁时，内部数据才会被释放
    }

    fn two_3() {
        // 在多线程中使用Arc

        // 创建一份共享数据
        let data = Arc::new(String::from("Hello"));

        // 克隆Arc 交给线程1
        let data1 = Arc::clone(&data);

        // 克隆Arc 交给线程2
        let data2 = Arc::clone(&data);

        // 克隆Arc 交给线程3
        let data3 = Arc::clone(&data);

        // 创建3个线程
        let handle1 = thread::spawn(move || {
            println!("线程 1: {}", data1);
        });

        let handle2 = thread::spawn(move || {
            println!("线程 2: {}", data2);
        });

        let handle3 = thread::spawn(move || {
            println!("线程 3: {}", data3);
        });
        // move 将datax 中的数据移动到线程中 移动的是Arc智能指针 不是String 所以主线程在的data依然可以使用

        handle1.join().unwrap();
        handle2.join().unwrap();
        handle3.join().unwrap();

        println!("主线程:{data}");

        // Arc默认只允许通过共享引用访问内部数据但是不允许随意通过多个共享所有者修改同一份数据
    }


    pub fn two_main() {
        two_1();
        tow_2();
        two_3();
    }
}

mod three {
    use std::sync::{Arc, Mutex};
    use std::thread;

    /// Arc<Mutex> : 多个线程共同拥有数据并且能修改数据

    fn three_1() {
        // 基本使用

        // 创建一个共享计数器 Arc允许多个线程拥有数据 Mutex保护内部的整数
        let count = Arc::new(Mutex::new(0));

        // 创建第一个线程使用的Arc副本
        let count_a = Arc::clone(&count);

        // 线程A
        let handle_a = thread::spawn(move || {
            // 将副本移动到线程 : 新线程可能比创建它的函数执行的更久
            // 使用 move 可以让闭包获取 count_a 的所有权 确保它在新线程中有效

            // 循环1000次
            for _ in 0..1000 {
                // 获取锁 : 如果另一个线程正在修改数据，就需要等待
                let mut num = count_a.lock().unwrap();

                // 修改共享数据
                *num += 1;

                // 当前循环结束，num 被销毁
                // MutexGuard 自动释放锁
            }
        });

        // 创建第二个线程使用的副本
        let count_b = Arc::clone(&count);

        // 创建线程b
        let handle_b = thread::spawn(move || {
            // 循环1000次
            for _ in 0..1000 {
                // 获取锁
                let mut num = count_b.lock().unwrap();

                // 修改共享数据
                *num += 1;
            }
        });

        handle_a.join().unwrap();
        handle_b.join().unwrap();

        // 获取最终结果
        let result = count.lock().unwrap();
        println!("{}",*result);
    }

    /// Arc实现了Send 可以安全地移动到其它线程
    /// 两个Trait :
    /// 1.Send : 所有权可以安全的转移到其它线程
    /// 2.Sync : 共享引用可以安全的在线程之间共享


    pub fn three_main() {
        three_1();
    }
}






fn main() {
    one::one_main();
    two::two_main();
    three::three_main();
}