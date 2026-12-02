// Rust 标准库提供了一个 std::io 模块，用于处理输入输出

use std::io::{self,Write};

fn main() {
    // 标准输出
    print!("Hello"); // 输出不换行
    println!(" Rust"); // 输出换行

    let x = 10;
    println!("{:?}",x); // 使用Debug格式输出x的内容


    let num = 255;
    println!("十进制：{}", num);
    println!("二进制：{:b}", num);
    println!("八进制：{:o}", num);
    println!("十六进制：{:x}", num);
    println!("十六进制大写：{:X}", num);

    // 标准输入

    // print! 不带换行时，stdout 是行缓冲的，内容可能不会立即显示，需要手动 flush
    print!("请输入:");
    io::stdout().flush().unwrap(); // 刷新缓冲区


    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("读取失败"); // 读取一行
    println!("你输入了:{input}");

}