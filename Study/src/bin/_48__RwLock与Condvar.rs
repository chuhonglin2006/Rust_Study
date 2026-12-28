//! RwLock 多个读者 一个写者 : 解决多个线程同时读取 独占写入的问题
//! Condvar 等待条件成立并接收通知 : 解决线程等待某个条件成立 以及被其它线程通知的问题



mod one {
    /// RwLock : 读写锁
    /// 读锁 : 允许多个线程同时拥有
    /// 写锁 : 同一时间只允许一个线程拥有 而且不能与读锁同时存在
    use std::sync::{RwLock,Arc};
    use std::thread;

    fn one_1() {
        // 基本使用

        // 创建一个读写锁
        let data = RwLock::new(100);

        // 获取读锁
        {
            let value = data.read().unwrap();
            println!("读取数据:{value}");
        }
        // 获取写锁
        {
            let mut value = data.write().unwrap();
            *value += 10;
            println!("修改数据:{value}");
        }
        // 再次读取
        {
            let value = data.read().unwrap();
            println!("最终数据:{value}");
        }

        // read() : 获取读锁 -> Result<RwLockReadGuard<'_, T>, PoisonError<...>>
        // RwLockReadGuard 是读锁守卫 : 可以读取内部数据、不能直接修改数据、多个线程可以同时持有锁、离开作用域自动释放

        // write() : 获取写锁 -> Result<RwLockWriteGuard<'_, T>, PoisonError<...>>
        // RwLockWriteGuard 是写锁守卫 : 可以读取修改内部数据 同一时间只能有一个写锁  持有写锁时，其他线程无法获取读锁或写锁离开作用域时自动释放写锁
    }

    fn one_2() {
        // 多个线程共享读写数据

        // Arc : 允许多个线程同时拥有数据
        // RwLock : 允许多个线程同时读取数据
        let data = Arc::new(RwLock::new(10));
        // Arc解决的是共享所有权问题 RwLock解决的是并发访问问题

        let mut handles = vec![];

        // 创建5个线程
        for i in 0..5 {
            let data = Arc::clone(&data);
            let handle = thread::spawn(move || {
                let value = data.read().unwrap();
                println!("读取线程:{i}:{}",*value);
            });
            handles.push(handle);
        }

        // 创建一个写入线程
        {
            let data = Arc::clone(&data);
            let handle = thread::spawn(move || {
                let mut value = data.write().unwrap();
                *value += 10;
                println!("修改后的数据:{}",*value);
            });
            handles.push(handle);
        }

        // 等待所有线程结束
        for handle in handles {
            handle.join().unwrap();
        }
    }

    /// 当文件需要大量线程读取 偶尔修改时 适合使用RwLock
    /// RwLock也不一定比Mutex快 它有额外的锁管理开销 而且不同平台的策略也不同
    /// 如果读写频率差不多 优先考虑简单的Mutex

    pub fn one_main() {
        one_1();
        one_2();
    }
}

mod two {
    /// Condvar : 条件变量
    /// 两个线程 一个读取一个写入 条件不满足时读取线程自动进入等待状态 当写入线程完成后通知读取线程 读取线程被唤醒 继续执行
    use std::sync::{Condvar,Mutex,Arc};
    use std::thread;
    use std::time::Duration;

    fn two_1() {
        // 基本使用

        // wait() : 等待条件变量通知 并释放 Mutex锁
        // notify_one() : 唤醒一个等待线程
        // notify_all() : 唤醒所有等待线程
        // wait 接收一个 MutexGuard 并且返回一个新的 MutexGuard

        let pair = Arc::new((
            Mutex::new(false), // 记录数据是否完成
            Condvar::new() // 负责通知等待线程
        ));

        let consumer_pair = Arc::clone(&pair);

        let consumer = thread::spawn(move || {
            // 获取Mutex和Condvar的引用
            let (lock,cvar) = &*consumer_pair;

            // 获取锁
            let mut ready = lock.lock().unwrap();
            println!("消费者:等待数据准备完成");

            // 如果数据没有准备好就一直等待
            while !*ready {
                // 使用while而不是if 是因为 虚假唤醒：线程可能在没人通知的情况下醒来
                // 条件可能又变了：多个消费者时，别的线程可能先抢到锁并把状态改回去

                // wait会释放锁并进入等待状态
                // 被唤醒后会重新获取锁
                ready = cvar.wait(ready).unwrap();
            }
            println!("消费者:数据已经准备好");
        });

        // 创建生产者线程
        let producer_pair = Arc::clone(&pair);
        let producer = thread::spawn(move || {
            thread::sleep(Duration::from_secs(1)); // 休眠2s

            let (lock,cvar) = &*producer_pair;

            // 获取锁
            let mut ready = lock.lock().unwrap();
            println!("生产者:正在准备数据");

            // 修改共享状态
            *ready = true;

            // 通知一个等待线程
            cvar.notify_one();
            println!("生产者:通知已经发送");
        });

        consumer.join().unwrap();
        producer.join().unwrap();
    }

    // Condvar通常必须配合Mutex 条件变量本身不存储业务条件 Condvar只负责让线程等待和被通知
    // 生产者需要先改条件 在通知 这样条件的修改和等待线程的检查由同一把锁保护能够避免通知时序问题
    // 不要在持锁期间进行耗时操作 否则其它线程可能长时间无法获取锁

    pub fn two_main() {
        two_1();
    }
}



fn main() {
    one::one_main();
    two::two_main();
}