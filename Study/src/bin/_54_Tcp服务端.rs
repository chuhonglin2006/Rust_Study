//! Tcp服务端


use std::io::{self,Read,Write};
use std::net::{TcpListener,TcpStream};
use std::thread;

fn handle(mut stream:TcpStream) -> io::Result<()> {
    let peer = stream.peer_addr()?; // 客户端地址
    let mut buf = [0u8;1024];

    loop {
        let n = stream.read(&mut buf)?; // 阻塞 直到有数据
        if n == 0 {
            println!("{peer}断开连接");
            return Ok(());
        }
        let msg = String::from_utf8_lossy(&buf[..n]);
        println!("收到 {peer}: {}", msg.trim_end());
        stream.write_all(&buf[..n])?;
    }
}

fn main() -> io::Result<()> {
    let listener = TcpListener::bind("0.0.0.0:8000")?;
    println!("监听:{}",listener.local_addr()?);

    // incoming() 不断返回新连接 循环不会自己结束
    for stream in listener.incoming() {
        let stream = stream?;
        thread::spawn(move || {
            if let Err(e) = handle(stream) {
                eprintln!("连接出错:{e}");
            }
        });
    }
    Ok(())
}