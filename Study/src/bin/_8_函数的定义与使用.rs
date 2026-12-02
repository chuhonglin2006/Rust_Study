// 函数的定义与使用

fn add(a: i32,b: i32) -> i32 { // 括号内为函数参数 -> 为函数返回值
    a + b // Rust中 函数体最后一个表达式会自动作为返回值 不需要return和加分号 中途提前退出才用 return
}

fn main() {
    let result = add(10,20); // 调用函数
    println!("{result}")
}

