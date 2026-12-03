// ============================================================
// 第 18 课：Result 类型
// ============================================================
// Result 用来表示：一个操作"可能成功，也可能失败"，失败时还会带上错误信息。
// 它也是一个枚举：
// enum Result<T, E> {
//     Ok(T),  // 成功，携带结果值（类型 T）
//     Err(E), // 失败，携带错误信息（类型 E）
// }
// Option 只能表示"有没有"，Result 还能说明"为什么没有（失败原因）"

use std::num::ParseIntError;

// 返回 Result：成功时是 i32，失败时错误信息是 String
fn func(a: i32, b: i32) -> Result<i32, String> {
    if b == 0 {
        Err(String::from("除数不能为0"))
    } else {
        Ok(a / b)
    }
}

// 【补充】? 运算符：遇到 Err 就立刻把错误返回给调用者，遇到 Ok 就取出里面的值继续往下走
// 函数的返回类型必须也是 Result，错误类型要能对得上
fn parse_double(s: &str) -> Result<i32, ParseIntError> {
    let n = s.parse::<i32>()?; // 解析失败就直接 return Err(...)
    Ok(n * 2)
}

fn main() {
    let result_1 = func(10, 2);
    let result_2 = func(10, 0);
    println!("{:?}\n{:?}", result_1, result_2); // Ok(5)  Err("除数不能为0")

    // ---------- 处理 Result ----------

    // 方法 1：match
    // 【修正】原注释"字符串解析法"不太准确，parse 是字符串的"解析方法"，把字符串转换成指定类型
    match "10".parse::<i32>() {
        // ::<i32> 叫 turbofish 语法，用来指定要解析成的类型
        Ok(n) => println!("解析成功:{n}"),
        Err(e) => println!("解析失败:{e}"), // 错误类型实现了 Display，可以直接打印
    }

    // 方法 2：if let（只关心成功的情况）
    if let Ok(n) = "10".parse::<i32>() {
        println!("解析成功:{n}")
    } else {
        println!("解析失败")
    }

    // 方法 3：unwrap / expect
    let n = "42".parse::<i32>().unwrap(); // 失败时 panic
    let m = "42".parse::<i32>().expect("解析失败"); // 失败时 panic，并显示自定义信息
    println!("{:?} {:?}", n, m);

    // ---------- 提供默认值 ----------
    let n_1 = "abc".parse::<i32>().unwrap_or(0); // 失败时用 0
    let n_2 = "abc".parse::<i32>().unwrap_or_default(); // 失败时用类型默认值（i32 是 0）
    println!("{:?} {:?}", n_1, n_2);

    // ---------- 判断状态 ----------
    let r: Result<i32, String> = Ok(5);
    println!("{}", r.is_ok()); // true
    println!("{}", r.is_err()); // false
    println!("{}", r.is_ok_and(|n| n > 10)); // false：成功，并且值大于 10 才为 true
    // 注意：is_ok_and 会消耗 r（拿走所有权），所以它必须放在对 r 的最后一次使用上

    // ---------- map：转换成功的值 ----------
    let x = "5".parse::<i32>().map(|n| n * 2);
    println!("{:?}", x); // Ok(10)
    let xx = "s".parse::<i32>().map(|n| n * 2); // 失败时错误原样保留，闭包不会执行
    println!("{:?}", xx); // Err(ParseIntError { kind: InvalidDigit })

    // ---------- ok：转为 Option ----------
    let a: Option<i32> = "42".parse::<i32>().ok(); // Some(42)
    let b: Option<i32> = "abc".parse::<i32>().ok(); // None（错误信息被丢弃）
    println!("{:?} {:?}", a, b);

    // ---------- or / or_else：尝试备选方案 ----------
    let p: Result<i32, String> = "abc".parse::<i32>().or(Ok(20)); // 失败就换成 Ok(20)
    let pp = "abc".parse::<i32>().or_else(|_| "10".parse::<i32>()); // 失败就执行闭包再尝试
    println!("{:?} {:?}", p, pp); // Ok(20) Ok(10)

    // ---------- as_ref：借用而不转移所有权 ----------
    let v: Result<String, String> = Ok(String::from("hi"));
    let len = v.as_ref().map(|s| s.len());
    println!("{:?} {:?}", v, len); // Ok("hi") Ok(2)，v 依然可用

    // ---------- ? 运算符（见上面的 parse_double 函数）----------
    println!("{:?}", parse_double("21")); // Ok(42)
    println!("{:?}", parse_double("x")); // Err(ParseIntError { kind: InvalidDigit })
}
