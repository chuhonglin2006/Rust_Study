/// mpsc 中有两种通道
/// channel() : 缓冲无上限 send 不阻塞 生产快于消费时内存会持续增长
/// sync_channel(n) : 缓冲最多n条 满了就会阻塞 生产者被迫放慢

mod one {
    use std::sync::mpsc;
    use std::thread;
    use std::time::Duration;

    fn _one_1() {
        // 基本使用

        // 创建一个容量为2的有界通道
        let (tx, rx) = mpsc::sync_channel::<i32>(2);

        // 发送三个数据
        tx.send(10).unwrap();
        tx.send(20).unwrap();

        println!("准备发送第三个数据");

        // 缓冲区已经满了，这里会阻塞
        tx.send(30).unwrap();
        // 发送线程阻塞 等待缓冲区空出位置 程序必须先执行这一句 才会执行下面的

        // 接收数据
        println!("{}", rx.recv().unwrap());
    }

    fn one_2() {
        // 解决办法 : 让接收操作在另一个线程中运行

        let (tx, rx) = mpsc::sync_channel::<i32>(2);

        // 接收线程
        let handle = thread::spawn(move || {
            // 不断接收数据
            while let Ok(value) = rx.recv() {
                println!("收到数据:{value}");
            }
            // 模拟耗时操作
            thread::sleep(Duration::from_millis(100));
        });

        // 发送数据
        for i in 1..=3 {
            tx.send(i).unwrap();
            println!("发送成功:{i}");
        }

        // 发送端离开作用域 接收线程最终收到断开信号
        drop(tx);

        handle.join().unwrap();

        // 发送线程负责发送接收线程负责接收接收线程每处理一个数据就会腾出缓冲区空间发送线程在缓冲区满时等待空间释放了继续发送

        // 背压 : 当下游处理速度跟不上上游生产速度时，通过阻塞发送端，迫使上游降低生产速度
        // 好处 : 控制内存占用 自动调节速度 提高稳定性 适合流水线
        // 有界通道只能限制通道中的排队数据，不能自动限制生产者内部已经读取的数据、正在处理的数据或其他缓存
    }

    fn one_3() {
        //sync_channel(0) : 缓冲区容量为 0 没有任何排队空间 这种通道叫做 会合通道

        let (tx, rx) = mpsc::sync_channel::<i32>(0);

        let handle = thread::spawn(move || {
            println!("准备发送");
            tx.send(100).unwrap();
            println!("数据已被接收");
        });

        // 主线程接收
        println!("主线程接准备接收");
        let value = rx.recv().unwrap();
        println!("收到:{value}");

        handle.join().unwrap();

        // 没有空间 必须与接收配对操作
    }

    fn one_4() {
        // SyncSender 常用方法
        // sync_channel() 返回的是 SyncSender 不是普通的 Sender

        let (tx, _rx) = mpsc::sync_channel::<i32>(1);

        // 1.send : 缓冲区有空位发送 没有阻塞 接收端断开 返回错误 返回 Result<(), SendError<T>>

        // 2.try_send : 与send不同 它不会因为缓冲区满了而阻塞 返回 Result<(), TrySendError<T>>
        // Full(value) : 缓冲区已满 发送失败   Disconnected(value)	接收端已经断开

        tx.send(10).unwrap();

        // 缓冲区已经满了
        match tx.try_send(20) {
            Ok(()) => {
                println!("发送成功");
            }
            Err(mpsc::TrySendError::Full(value)) => {
                println!("缓冲区已满,数据是:{value}");
            }
            Err(mpsc::TrySendError::Disconnected(value)) => {
                println!("接收端断开,数据是:{value}");
            }
        }

        // try_send() 不希望当前线程阻塞，可以自行决定重试、丢弃或保存数据
    }

    pub fn one_main() {
        one_2();
        one_3();
        one_4();
    }
}

mod two {
    use std::fs::File;
    use std::io::{BufRead, BufReader};
    use std::sync::mpsc;
    use std::thread;

    /// 流水线操作
    /// 假设要处理一个文件 可以把任务拆为 3 个阶段
    /// 1. 读取数据并且发送给下一个线程
    /// 2. 接收文本 进行转换 计算等操作
    /// 3. 接收处理结果 统计等
    /// 三个阶段分别由三个线程负责 它们之间通过有界通道传递数据

    fn two_1() {
        // 1.创建两个通道

        // 读取阶段 -> 处理阶段 缓冲区最多存放两条 String
        let (read_send, read_recv) = mpsc::sync_channel::<String>(2);

        // 处理阶段 -> 汇总阶段 缓冲区最多存放两条 String
        let (process_send, process_recv) = mpsc::sync_channel::<String>(2);

        // 2.读取线程
        let reader_handle = thread::spawn(move || {
            // 打开文件
            let file = File::open("Study/data.txt").unwrap();
            // 使用BufReader 提高文件读取效率
            let reader = BufReader::new(file);
            // 按行读取文件
            for line in reader.lines() {
                // 处理每行可能发生的错误
                let text = line.unwrap();
                println!("读取:{text}");

                // 发送给处理线程
                read_send.send(text).unwrap();
            }
            println!("读取文件完毕");
            // 线程结束后 read_send 被释放
            // 处理线程会通过recv感知到通道关闭
        });

        // 3.处理线程
        let process_handle = thread::spawn(move || {
            // 不断接收读取线程发送的数据
            while let Ok(text) = read_recv.recv() {
                println!("正在处理:{text}");

                // 将文本转为大写
                let result = text.to_uppercase();
                println!("处理结果:{result}");

                // 处理结束后将结果发送给汇总线程
                process_send.send(result).unwrap();
            }
            println!("所有数据处理完毕");
            // process_handle 所在线程结束后
            // process_send 被释放
        });

        // 4.汇总线程
        let aggregator_handle = thread::spawn(move || {
            let mut count = 0;
            let mut total_length = 0;

            // 不断接收处理线程发送的数据

            while let Ok(value) = process_recv.recv() {
                println!("收到结果:{value}");
                count += 1;

                // 统计字符串数量
                total_length += value.chars().count();
            }

            // 处理线程关闭发送端后 循环结束
            println!("=====最终统计=====");
            println!("处理的数据条数:{count}");
            println!("总字符数:{total_length}");
        });

        // 5.等待三个线程结束
        reader_handle.join().unwrap();
        process_handle.join().unwrap();
        aggregator_handle.join().unwrap();
        println!("全部完成");
    }

    pub fn two_main() {
        two_1();
    }
}

mod three {
    use std::sync::mpsc;
    use std::thread;

    /// 多生产者 单消费者
    /// SyncSender 可以克隆

    fn three_1() {
        let (tx, rx) = mpsc::sync_channel::<i32>(5);

        // 克隆发送端
        let tx2 = tx.clone();

        let h1 = thread::spawn(move || {
            for i in 1..=3 {
                tx.send(i).unwrap();
            }
        });

        let h2 = thread::spawn(move || {
            for i in 4..=6 {
                tx2.send(i).unwrap();
            }
        });

        // 主线程负责接收
        for value in rx {
            println!("收到:{value}");
        }

        h1.join().unwrap();
        h2.join().unwrap();
    }
    /// rx 可以使用 for value in rx 持续接收数据，直到所有发送端关闭
    /// 多个生产者同时发送时，不能假设不同发送者之间的数据一定按照某个预先指定的顺序到达

    pub fn three_main() {
        three_1();
    }
}

fn main() {
    one::one_main();
    two::two_main();
    three::three_main();
}
