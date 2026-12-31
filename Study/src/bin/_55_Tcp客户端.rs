//! Tcp客户端

use std::io::{self, BufReader, BufRead, Write};
use std::net::TcpStream;

fn send(msg:String) -> io::Result<String> {
    let mut stream = TcpStream::connect("127.0.0.1:8000")?;
    stream.write_all(msg.as_ref())?;
    let mut replay = String::new();
    BufReader::new(&stream).read_line(&mut replay)?;
    Ok(replay)
}


fn main() -> io::Result<()> {
    loop {
        let mut msg = String::new();
        print!("请输入要发送的信息:");
        io::stdout().flush()?;
        io::stdin().read_line(&mut msg)?;

        match send(msg) {
            Ok(msg) => {
                println!("收到:{msg}");
            }
            Err(e) => {
                println!("发生错误:{e}");
            }
        }
    }
}