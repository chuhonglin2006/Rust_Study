/// Rust线程基础



mod one {
    use std::thread;

    fn one_1() {
        use std::time::Duration;
        // 创建线程
        let handle = thread::spawn(|| {
            // spawn接收一个闭包 返回JoinHandle<T>

            for i in 1..5 {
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
        // 获取返回值
        let h = thread::spawn(|| {
            let a = 1 + 1;
            return a;
        });

        match h.join() {
            Ok(result) => println!("结果:{result}"),
            Err(_) => println!("子线程出错了")
        }
    }

    fn one_3() {
        // move 闭包与所有权
        let v = vec![1,2,3,4,5];

        // let h = thread::spawn(|| println!("{:?}",v));
        // 编译错误 : 闭包可能比 v 活的更久

        // 使用move 将所有权转移进闭包
        let h = thread::spawn(move || println!("{:?}",v));
        h.join().unwrap();
    }

    fn one_4() {
        // 作用域线程
        // 如果想在子线程中直接借用局部变量 不想move可以使用作用域线程
        let mut data = vec![1,2,3,4];
        let mut total = 0;

        thread::scope(|s| {
            s.spawn(|| println!("读取:{:?}",data));
            s.spawn(|| total += data.iter().sum::<i32>());
        }); // 离开 scope 时 所有子线程自动 join
        println!("total:{total}");
        data.push(5); // scope 结束后可以正常使用
        // scope 保证其中的线程在作用域结束前全部完成,所以借用是安全的
    }

    fn one_5() {
        // 线程构建器与常用函数
        let handle = thread::Builder::new()
            .name(String::from("work_1")) // 线程名
            .stack_size(4 * 1024 * 1024)// 分配的栈内存
            .spawn(|| {
                println!("我是:{:?}",thread::current().name());
            }).unwrap(); // 创建失败会返回 io::Result
        handle.join().unwrap();

        // 常用函数
        /*
        thread::sleep() 休眠当前线程
        thread::yield_now() 主动让出cpu时间片
        thread::current() 获取当前线程句柄 (名字,id)
        thread::park() / handle.thread().unpark() 挂起 / 唤醒线程
        thread::available_parallelism() 查询可用并行度 (核数)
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