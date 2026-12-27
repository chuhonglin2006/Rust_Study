// ============================================================
// 第 15 课：输入与输出
// ============================================================
// Rust 标准库提供了 std::io 模块，用于处理输入输出

// 引入 io 模块本身（self 表示 std::io，这样可以写 io::stdin()）和 Write 这个 trait
// 只有引入了 Write，才能调用 flush() 等写入相关的方法
use std::io::{self, Write};

fn main() {
    // ---------- 标准输出 ----------
    print!("Hello"); // 输出，不换行
    println!(" Rust"); // 输出，并换行（所以这两行合起来是：Hello Rust）

    let x = 10;
    println!("{:?}", x); // {:?} 使用 Debug 格式输出，适合调试；Option、Vec、结构体（需 derive(Debug)）都能这样打印

    // ---------- 不同进制输出 ----------
    let num = 255;
    println!("十进制：{}", num); // 255
    println!("二进制：{:b}", num); // 11111111
    println!("八进制：{:o}", num); // 377
    println!("十六进制：{:x}", num); // ff
    println!("十六进制大写：{:X}", num); // FF

    // 常用的格式控制：
    println!("带前缀：{:#b} {:#x}", num, num); // 0b11111111 0xff
    println!("宽度 8、右对齐：[{:>8}]", num); // [     255]
    println!("宽度 8、补零：[{:08}]", num); // [00000255]
    println!("保留两位小数：{:.2}", 3.149); // 3.14

    // ---------- 标准输入 ----------
    // print! 不带换行时，标准输出是"行缓冲"的：没遇到换行就可能先不显示，
    // 导致提示语还没出来就开始等输入了，所以需要手动 flush（立刻刷新缓冲区）
    print!("请输入:");
    io::stdout().flush().unwrap(); // flush 返回 Result，unwrap() 表示：失败就直接 panic

    let mut input = String::new(); // 准备一个空的 String 来存放输入，要修改所以加 mut
    io::stdin().read_line(&mut input).expect("读取失败"); // 读取一整行，追加到 input 里
                                                          // &mut input：把可变引用传给 read_line，它才能往里面写数据
                                                          // read_line 返回 Result，expect 表示：失败时 panic 并显示这段自定义信息

    // read_line 会把用户按下的回车（换行符）也一并读进来，
    // 原代码直接打印会多出一个空行；用 trim() 去掉首尾空白和换行
    let input = input.trim();
    println!("你输入了:{input}");

    // 如果想把输入当数字使用，需要再 parse（返回 Result，因为用户可能输入非数字）：
    // let n: i32 = input.parse().expect("请输入数字");
}
