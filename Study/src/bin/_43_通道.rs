

mod one {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    fn one_1() {
        // 1.recv 没有消息时 一直阻塞 可能的错误:RecvError(已断开)
        let (tx,rx) = mpsc::channel();

        let handle = thread::spawn(move || {
            let msg = String::from("Hello");
            tx.send(msg).unwrap();
            // println!("{msg}"); // 编译错误 msg 已经被移动
        });

        println!("收到:{}",rx.recv().unwrap());
        handle.join().unwrap();

        // send把值的所有权交给接收方 发送方就不能再访问了
        // 如果rx被丢弃了 send会返回Err(SendErr(value)) 原来的值可以在错误中提取
    }

    fn one_2() {
        // 2.try_recv 没有消息时 立即返回 可能的错误:Empty / Disconnected

        let (tx,rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let msg = String::from("Hello");
            tx.send(msg).unwrap();
        });

        // try_recv 适合一边做别的事一边检查消息
        use std::sync::mpsc::TryRecvError;
        loop {
            match rx.try_recv() {
                Ok(msg) => println!("收到:{msg}"),
                Err(TryRecvError::Empty) => {
                    // 做点别的事 不能空转 否则会占满cpu
                    thread::sleep(Duration::from_millis(50));
                }
                Err(TryRecvError::Disconnected) => break
            }
        }
        handle.join().unwrap();
    }

    fn one_3() {
        // recv_timeout(dur) 没有消息时 最多等待 dur 可能的错误:Timeout / Disconnected

        let (tx,rx) = mpsc::channel();
        let handle = thread::spawn(move || {
            let msg = String::from("Hello");
            tx.send(msg).unwrap();
        });

        // recv_timeout 适合心跳 超时检测
        use std::sync::mpsc::RecvTimeoutError;

        match rx.recv_timeout(Duration::from_secs(1)) {
            Ok(msg) => println!("收到:{msg}"),
            Err(RecvTimeoutError::Timeout) => println!("超时了"),
            Err(RecvTimeoutError::Disconnected) => println!("发送端已关闭")
        }
        handle.join().unwrap();
    }

    fn one_4() {
        // 多生产者与迭代器
        let (tx,rx) = mpsc::channel();

        for id in 0..3 {
            let tx = tx.clone(); // 每个线程一个 Sender

            thread::spawn(move || {
                for j in 0..3 {
                    tx.send(format!("生产者:{id},消息:{j}")).unwrap();
                    thread::sleep(Duration::from_millis(100));
                }
            });
        }

        drop(tx); // 丢掉原始的 tx : 主线程自己握着一个发送端 通道永远不会断开 for循环会一直卡住
        for msg in rx { // 所有 Sender 销毁后 循环自动结束
            println!("{msg}");
        }
        println!("全部结束");
    }

    // channel() 是无界的 send不会产生阻塞 生产远快于消费时内存会不断增长
    // mpsc::sync_channel(n) 是有界的,缓冲区满了 send 会阻塞,形成背压




    pub fn one_main() {
        one_1();
        one_2();
        one_3();
        one_4();
    }
}



















fn main() {
    one::one_main();

}