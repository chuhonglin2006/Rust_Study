//! 线程池：生产者-消费者模型
//! execute 向通道中放任务（生产者），n 个 worker 线程从通道中取任务执行（消费者）

mod threadpool {
    use std::sync::{mpsc, Arc, Mutex};
    use std::thread;

    // Job 是“一个任务”的类型别名
    // dyn FnOnce() : 任意一个无参数、无返回值、只需能调用一次的闭包
    // Box<...>     : 每个闭包的类型和大小都不同，装箱后才能放进同一个通道
    // Send         : 闭包可以安全地转移到另一个线程
    // 'static      : 闭包不能借用可能提前销毁的局部变量
    type Job = Box<dyn FnOnce() + Send + 'static>;

    pub struct ThreadPool {
        // 每个 worker 线程的句柄，用于在最后 join
        workers: Vec<thread::JoinHandle<()>>,
        // 通道的发送端；用 Option 包起来，才能在 drop 中用 take() 把它拿出来销毁
        sender: Option<mpsc::Sender<Job>>,
    }

    impl ThreadPool {
        /// 创建一个有 n 个 worker 的线程池
        pub fn new(n: usize) -> Self {
            // 0 个线程的话，任务永远没人执行
            assert!(n > 0);

            // 创建通道：sender 放任务，receiver 取任务
            let (sender, receiver) = mpsc::channel::<Job>();

            // mpsc 是“多生产者、单消费者”，Receiver 只有一个且不能克隆
            // Arc：让多个线程共同拥有它
            // Mutex：保证同一时刻只有一个线程在用它
            let receiver = Arc::new(Mutex::new(receiver));

            let workers = (0..n)
                .map(|_| {
                    // 只增加引用计数，大家指向的仍是同一个 receiver
                    let receiver = Arc::clone(&receiver);

                    // move：把这份 Arc 的所有权交给新线程
                    thread::spawn(move || loop {
                        // 1. lock()   抢锁
                        // 2. unwrap() 拿到锁的守卫
                        // 3. recv()   阻塞等待任务
                        // 语句结束时守卫被销毁，锁随即释放
                        let msg = receiver.lock().unwrap().recv();

                        match msg {
                            Ok(job) => {
                                // 执行任务，此时已经不持有锁，其他线程可以取任务
                                // catch_unwind 拦住 panic，让 worker 继续工作
                                if std::panic::catch_unwind(std::panic::AssertUnwindSafe(job)).is_err() {
                                    eprintln!("某个任务panic了");
                                }
                            }
                            // 发送端已关闭，并且队列已取空：退出循环，线程结束
                            Err(_) => break,
                        }
                    })
                })
                // 迭代器是惰性的，执行到 collect 时线程才真正被创建
                .collect();

            ThreadPool { workers, sender: Some(sender) }
        }

        /// 提交一个任务。只负责放进队列，立即返回，不等任务执行
        pub fn execute<F>(&self, f: F)
        where
            F: FnOnce() + Send + 'static,
        {
            self.sender
                .as_ref() // &Option<Sender> -> Option<&Sender>，只借用不拿走
                .unwrap() // 线程池存活期间一定是 Some
                .send(Box::new(f)) // 装箱后发入通道
                .unwrap(); // 接收端全部销毁时才会失败
        }
    }

    impl Drop for ThreadPool {
        fn drop(&mut self) {
            // 第一步：销毁发送端，即关闭通道
            drop(self.sender.take());

            // 第二步：逐个等待 worker 结束
            // drain 把句柄移出 Vec，因为 join 需要所有权
            for w in self.workers.drain(..) {
                let _ = w.join();
            }
        }
    }
}

fn main() {
    use std::thread;
    use std::time::{Duration, Instant};
    use threadpool::ThreadPool;

    // 用睡眠 10 毫秒模拟一个耗时任务
    fn work() {
        thread::sleep(Duration::from_millis(10));
    }

    let start = Instant::now();

    {
        let pool = ThreadPool::new(10);

        for i in 0..=1000 {
            // move：把 i 复制进闭包，任务执行时循环变量早已变化
            pool.execute(move || {
                work();
                println!("任务:{i}完成,线程:{:?}", thread::current().id());
            });
        }
    } // pool 离开作用域，自动调用 drop，在这里等待全部任务完成

    println!("总耗时:{:?}", start.elapsed());
}