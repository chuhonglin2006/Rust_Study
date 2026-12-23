// ============================================================================
// 第 43 课：通道（Channel）
// ============================================================================
// 通道用于线程之间传递消息：发送端 tx（Sender）-> 接收端 rx（Receiver）。
// mpsc = multi producer, single consumer（多个生产者，一个消费者）。
//
// 【三种接收方式】
//   recv()              一直阻塞到有消息        RecvError
//   try_recv()          立即返回                Empty / Disconnected
//   recv_timeout(dur)   最多等待 dur            Timeout / Disconnected
//
// 所有发送端都被销毁、且缓冲的消息取完后，通道才算断开。

mod one {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    fn one_1() {
        // ------------------------------------------------------------------------
        // 一、recv：阻塞接收
        // ------------------------------------------------------------------------
        // 1.recv 没有消息时 一直阻塞 可能的错误:RecvError(已断开)
        let (tx,rx) = mpsc::channel(); // 返回 (发送端, 接收端)，消息类型由编译器根据 send 推断

        let handle = thread::spawn(move || { // move 把 tx 交给子线程
            let msg = String::from("Hello");
            tx.send(msg).unwrap();
            // println!("{msg}"); // 编译错误 msg 已经被移动
        });

        println!("收到:{}",rx.recv().unwrap());
        handle.join().unwrap();

        // send把值的所有权交给接收方 发送方就不能再访问了
        // 如果 rx 已被丢弃，send 返回 Err(SendError(value))，可以从错误里取回原来的值
    }

    fn one_2() {
        // ------------------------------------------------------------------------
        // 二、try_recv：非阻塞接收
        // ------------------------------------------------------------------------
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
                Err(TryRecvError::Disconnected) => break // 子线程结束后 tx 被销毁，通道断开，退出循环
            }
        }
        handle.join().unwrap();
    }

    fn one_3() {
        // ------------------------------------------------------------------------
        // 三、recv_timeout：限时等待
        // ------------------------------------------------------------------------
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
        // ------------------------------------------------------------------------
        // 四、多生产者与迭代器
        // ------------------------------------------------------------------------
        // 多生产者与迭代器
        let (tx,rx) = mpsc::channel();

        for id in 0..3 {
            let tx = tx.clone(); // 每个线程一个 Sender

            thread::spawn(move || { // 这些线程没有保存句柄：for msg in rx 会一直等到它们全部结束发送
                for j in 0..3 {
                    tx.send(format!("生产者:{id},消息:{j}")).unwrap();
                    thread::sleep(Duration::from_millis(100));
                }
            });
        }

        drop(tx); // 丢掉原始的 tx : 主线程自己握着一个发送端 通道永远不会断开 for循环会一直卡住
        for msg in rx { // 所有 Sender 销毁后循环自动结束
            println!("{msg}");
        }
        println!("全部结束");
    }

    // ------------------------------------------------------------------------
    // 五、有界通道
    // ------------------------------------------------------------------------
    // channel() 是无界的 send不会产生阻塞 生产远快于消费时内存会不断增长
    // mpsc::sync_channel(n) 是有界的,缓冲区满了 send 会阻塞,形成背压
// 用法：let (tx, rx) = mpsc::sync_channel::<String>(10);
// 容量为 0 时，send 会一直等到接收方取走这条消息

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
