// String 字符串

// String：拥有所有权、可增长、通常存储在堆上
// &str：字符串切片，是对字符串数据的借用


fn main() {
    let name: &str = "Tom";

    let mut message = String::from("Hello");

    /*两者的区别:
    对比	          String	&str
    是否拥有数据	    是	     否
    是否可以增长	   可以	 不可以直接增长
    是否可以修改内容  可以	 不可以通过共享引用修改
    是否通常分配堆内存	是	    不一定
    */

    message.push_str(" Rust"); // 追加内容

    println!("{name}");
    println!("{message}");

    // 字符串的拼接
    let mut info = String::from("Hello");
    info.push(' '); // 追加一个字符
    info.push_str("World"); // 追加一个字符串
    println!("{info}");
    let s1 = String::from("hello");
    let s2 = String::from("Rust");

    let s3 = s1 + &s2; // 可以使用 + 运算符拼接
    // s1的所有权被移动 s2为引用 没有移动 后面不能使用s1
    println!("{s3}");

    // 如果不想移动所有权 使用 format!
    let s4 = format!("{s3}{s2}");
    println!("{s4}");


    // 字符串长度
    let s = String::from("Hello默默");
    println!("字节数:{}",s.len());
    println!("字符数:{}",s.chars().count());
}