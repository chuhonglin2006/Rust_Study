// 变量遮蔽

// Rust 允许使用相同变量名重新声明变量

fn main() {
    let number = 10;
    let number = number + 10;
    let number = number + 10;
    let number = number + 10;
    println!("{number}");

    // 与 mut 不同 遮蔽允许修改变量的类型
    let num = "100"; // string
    let num = num.len(); // 无符号整数类型
    println!("{num}");
    
}