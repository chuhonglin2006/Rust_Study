// ============================================================================
// 第 42 课：作用域线程
// ============================================================================
// 第 41 课的 thread::spawn 不能借用局部变量；thread::scope 可以，
// 因为它保证 scope 返回前，里面的线程全部结束。
//
// 【和 spawn 对比】
//   spawn  ：闭包要求 'static，通常要 move；需要手动 join
//   scope  ：可以直接借用局部变量；离开作用域自动 join

mod one {
    use std::thread;

    fn one_1() {
        // ------------------------------------------------------------------------
        // 一、借用局部变量
        // ------------------------------------------------------------------------
        // thread::scope 保证作用域内的线程在 scope 返回前全部结束，所以可以安全借用局部变量
        let v = vec![1, 2, 3];
        let mut count = 0;

        thread::scope(|s| {
            s.spawn(|| println!("长度:{}", v.len())); // 不可变借用 v
            s.spawn(|| println!("首元素:{}", v[0])); // 多个线程可以同时读取
            s.spawn(|| count += 1); // 可变借用：同一时间只能给一个线程
        }); // 这里会自动join所有线程
        println!("{:?}", v);
        println!("{count}"); // 借用结束后 变量照常使用

        // 借用规则 要么多个 &T 要么一个 &mut T 两个线程同时修改 count会编译失败
        // s.spawn 返回 ScopedJoinHandle，join() 得到 thread::Result<T>；scope 本身返回外层闭包的返回值
        // 如果某个没有手动 join 的线程 panic 了，scope 结束时也会 panic
    }

    fn one_2() {
        // ------------------------------------------------------------------------
        // 二、thread::Builder
        // ------------------------------------------------------------------------
        // thread::Builder :  线程构建
        let handle = thread::Builder::new()
            .name(String::from("Work-1")) // 线程名
            .stack_size(4 * 1024 * 1024) //栈大小
            .spawn(|| {
                let t = std::thread::current(); // 获取当前线程句柄
                println!("我是:{:?}", t.name());
            })
            .expect("创建线程失败"); // expect：创建失败时 panic 并显示这句提示
        handle.join().unwrap();

        // 线程名会出现在 panic信息和调试信息中
        // name() 返回 Option<&str>：主线程是 Some("main")，未命名的子线程是 None
    }

    pub fn one_main() {
        one_1();
        one_2();
    }
}

fn main() {
    one::one_main();
}
