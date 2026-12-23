mod one {
    use std::thread;


    fn one_1() {
        // thread::scope : 保证作用域内的线程在 scop 返回前一定全部结束 所以可以安全的借用局部变量
        let v = vec![1,2,3];
        let mut count = 0;

        thread::scope(|s| {
            s.spawn(|| println!("长度:{}",v.len())); // 不可变借用 v
            s.spawn(|| println!("首元素:{}",v[0])); // 多个线程可以同时读取
            s.spawn(|| count += 1); // 可变借用 只能给一个线程
        }); // 这里会自动join所有线程
        println!("{:?}",v);
        println!("{count}"); // 借用结束后 变量照常使用

        // 借用规则 要么多个 &T 要么一个 &mut T 两个线程同时修改 count会编译失败
        // 返回值 s.spwan返回ScopedJoinHandle join()得到thread::Result<T> scop 本身返回外层闭包的返回值
        // 如果某个没有手动join的线程 panic了  scope结束时也会panic
    }

    fn one_2() {
        // thread::Builder :  线程构建
        let handle = thread::Builder::new()
            .name(String::from("Work-1")) // 线程名
            .stack_size(4 * 1024 * 1024) //栈大小
            .spawn(|| {
                let t = std::thread::current(); // 获取当前线程句柄
                println!("我是:{:?}",t.name());
            }).expect("创建线程失败");
        handle.join().unwrap();

        // 线程名会出现在 panic信息和调试信息中
        // name 返回 Option<&str> 主线程是 main 未命名 为None
    }




    pub fn one_main() {
        one_1();
        one_2();

    }
}













fn main() {
    one::one_main();

}