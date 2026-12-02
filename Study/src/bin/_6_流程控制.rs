// 流程控制



fn main() {
    // if 条件判断
    let age = 20;
    if age >= 18 {
        print!("成年\n");
    } else if age < 0 {
        println!("年龄不合法\n")
    } else {
        println!("未成年\n")
    }

    // if 表达式  Rust 的 if 不仅能控制流程，还能返回值
    let result = if age >= 18 {
        "成年人\n"
    } else {
        "未成年人\n"
    };
    println!("{result}")
}