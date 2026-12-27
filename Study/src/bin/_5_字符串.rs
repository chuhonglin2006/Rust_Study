// ============================================================
// 第 5 课：字符串（String 与 &str）
// ============================================================
// Rust 里最常用的两种字符串类型：
//   String：拥有所有权、可增长、数据通常存储在堆上
//   &str  ：字符串切片，是对字符串数据的"借用"（只看不拥有）

fn main() {
    // 直接写在代码里的 "Tom" 就是 &str 类型（字符串字面量）
    let name: &str = "Tom";

    // String::from 把字面量变成拥有所有权的 String；要修改必须加 mut
    let mut message = String::from("Hello");

    /* 两者的区别：
    对比              String        &str
    是否拥有数据       是            否
    是否可以增长       可以          不可以直接增长
    是否可以修改内容   可以          不可以通过共享引用修改
    是否通常分配堆内存  是            不一定（字面量存在程序的只读数据区）
    */

    message.push_str(" Rust"); // 在末尾追加一个字符串

    println!("{name}");
    println!("{message}"); // Hello Rust

    // ---------- 字符串的拼接 ----------
    let mut info = String::from("Hello");
    info.push(' '); // push：追加【一个字符】（用单引号 ' '）
    info.push_str("World"); // push_str：追加【一个字符串】（用双引号 "World"）
    println!("{info}"); // Hello World

    let s1 = String::from("hello");
    let s2 = String::from("Rust");

    // 方法一：用 + 运算符拼接
    let s3 = s1 + &s2; // + 左边必须是 String，右边必须是 &str（&s2 是 &String，会自动转换成 &str）
                       // s1 的所有权被"移动"进了 + 运算，之后不能再使用 s1；
                       // s2 只是被借用（加了 &），没有被移动，后面还能继续用
    println!("{s3}"); // helloRust

    // 方法二：如果不想移动所有权，使用 format! 宏
    // format! 用法和 println! 一样，但返回一个新的 String，不会拿走任何参数的所有权
    let s4 = format!("{s3}{s2}");
    println!("{s4}"); // helloRustRust

    // ---------- 字符串长度 ----------
    let s = String::from("Hello默默");
    println!("字节数:{}", s.len()); // 11：英文字母每个占 1 字节，Hello 共 5；UTF-8 下每个汉字占 3 字节，2 个汉字共 6
    println!("字符数:{}", s.chars().count()); // 7：5 个字母 + 2 个汉字
                                              // 注意：len() 返回的是"字节数"而不是"字符数"，数字符个数要用 chars().count()
}
