// ============================================================================
// 第 41 课：线程基础
// ============================================================================
// 线程让程序同时执行多段代码。Rust 用所有权和借用规则，在编译期阻止数据竞争。
//
// 【本课内容】
//   thread::spawn       创建线程，返回 JoinHandle
//   join()              等待线程结束并取得返回值
//   move 闭包           把数据的所有权交给线程
//   thread::scope       作用域线程，可以直接借用局部变量
//   thread::Builder     设置线程名、栈大小
//
// 注意：多个线程的执行顺序由操作系统调度，每次运行的打印顺序可能不同。

mod one {
    use std::thread;

    // ------------------------------------------------------------------------
    // 一、创建线程与 join
    // ------------------------------------------------------------------------
    fn one_1() {
        use std::time::Duration;
        // 创建线程
        let handle = thread::spawn(|| {
            // spawn接收一个闭包 返回JoinHandle<T>

            for i in 1..5 {
                // 1..5 左闭右开，打印 1 到 4
                println!("子线程:{i}");
                thread::sleep(Duration::from_micros(100));
                // 创建一个 100 微秒(百万分之一秒,即 0.1 毫秒)的时间长度。
            }
        });

        for i in 1..3 {
            println!("主线程:{i}");
            thread::sleep(Duration::from_micros(100));
        }

        handle.join().unwrap(); // 等待子线程结束
                                // 主线程结束时程序会直接退出 子线程会被强制终止 所以需要join等待子线程
                                // join() 会阻塞当前线程,返回 Result<T, Box<dyn Any + Send>>:Ok是闭包的返回值,Err表示子线程panic了
    }

    fn one_2() {
        // ------------------------------------------------------------------------
        // 二、获取线程返回值
        // ------------------------------------------------------------------------
        // 获取返回值
        let h = thread::spawn(|| {
            let a = 1 + 1;
            return a; // 闭包的返回值就是 join() 拿到的 Ok 值（也可以直接写 a）
        });

        match h.join() {
            Ok(result) => println!("结果:{result}"),
            Err(_) => println!("子线程出错了"),
        }
    }

    fn one_3() {
        // ------------------------------------------------------------------------
        // 三、move 闭包
        // ------------------------------------------------------------------------
        // move 闭包与所有权
        let v = vec![1, 2, 3, 4, 5];

        // let h = thread::spawn(|| println!("{:?}",v));
        // 编译错误：新线程可能比 v 活得更久
        // spawn 要求闭包是 'static 的：不能借用函数里的局部变量

        // 使用move 将所有权转移进闭包
        let h = thread::spawn(move || println!("{:?}", v));
        h.join().unwrap();
    }

    fn one_4() {
        // ------------------------------------------------------------------------
        // 四、作用域线程
        // ------------------------------------------------------------------------
        // 作用域线程
        // 如果想在子线程中直接借用局部变量 不想move可以使用作用域线程
        let mut data = vec![1, 2, 3, 4];
        let mut total = 0;

        thread::scope(|s| {
            s.spawn(|| println!("读取:{:?}", data)); // 不可变借用 data
            s.spawn(|| total += data.iter().sum::<i32>()); // 可变借用 total，同时不可变借用 data
        }); // 离开 scope 时 所有子线程自动 join
        println!("total:{total}");
        data.push(5); // scope 结束后可以正常使用
                      // scope 保证其中的线程在作用域结束前全部完成,所以借用是安全的
    }

    fn one_5() {
        // ------------------------------------------------------------------------
        // 五、Builder 与常用函数
        // ------------------------------------------------------------------------
        // 线程构建器与常用函数
        let handle = thread::Builder::new()
            .name(String::from("work_1")) // 线程名
            .stack_size(4 * 1024 * 1024) // 分配的栈内存
            .spawn(|| {
                // Builder 的 spawn 返回 io::Result<JoinHandle>
                println!("我是:{:?}", thread::current().name());
            })
            .unwrap(); // 创建失败会返回 io::Result
        handle.join().unwrap();

        // 常用函数
        /*
        thread::sleep() 休眠当前线程
        thread::yield_now() 主动让出cpu时间片
        thread::current() 获取当前线程句柄 (名字,id)
        thread::park() / handle.thread().unpark() 挂起 / 唤醒线程
        thread::available_parallelism() 查询可用并行度 (核数) // thread::available_parallelism() 查询可用并行度（通常等于逻辑核心数）
        */
    }

    pub fn one_main() {
        one_1();
        one_2();
        one_3();
        one_4();
        one_5();
    }
}

fn main() {
    one::one_main();
}
