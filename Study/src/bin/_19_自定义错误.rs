// ============================================================
// 第 19 课：自定义错误
// ============================================================
// 实际程序里的错误来源很多（解析失败、范围不对、文件不存在……），
// 自定义错误就是：把这些不同来源的错误，统一成你自己的一个类型。

use std::error::Error;
use std::fmt;
use std::num::ParseIntError;

// ---------- 第一步：用 enum 定义错误类型 ----------
#[derive(Debug)] // 让它能用 {:?} 打印（Error trait 要求必须实现 Debug）
enum AgeError {
    NotANumber, // 输入的不是数字
    TooSmall,   // 太小
    TooLarge,   // 太大
}

// ---------- 第二步：实现 Display，让错误信息对用户更友好 ----------
// {} 打印时调用的就是 Display；{:?} 打印时调用的是 Debug
impl fmt::Display for AgeError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            // write! 把内容写入 f，写法和 println! 一样
            AgeError::NotANumber => write!(f, "输入的不是数字"),
            AgeError::TooSmall => write!(f, "年龄不能小于1"),
            AgeError::TooLarge => write!(f, "年龄不能大于120"),
        }
    }
}

// ---------- 第三步：实现 From，自定义错误转换 ----------
// 表示"给 AgeError 实现 From<ParseIntError>"，即如何把 ParseIntError 变成 AgeError
impl From<ParseIntError> for AgeError {
    // 参数 _ 是传入的原始错误（我们不需要里面的细节，用 _ 忽略）
    // Self 指当前正在实现的目标类型，也就是 AgeError
    fn from(_: ParseIntError) -> Self {
        AgeError::NotANumber
    }
    // 实现了这个方法后，下面函数里的 ? 就会自动调用 AgeError::from(error)，
    // 不需要再手动转换了
}

// ---------- 第四步：实现 Error trait ----------
// 让错误类型能够融入标准错误处理体系（例如可以装进 Box<dyn Error>，与其他错误一起传递）
// 空的 {} 即可，因为 Error 的方法都有默认实现；前提是已经实现了 Debug 和 Display
impl Error for AgeError {}

fn check_age(input: &str) -> Result<u32, AgeError> {
    // parse 出错时是 ParseIntError，? 会自动通过上面的 From 转成 AgeError 再返回
    let age: u32 = input.parse()?;
    if age < 1 {
        return Err(AgeError::TooSmall);
    }
    if age > 120 {
        return Err(AgeError::TooLarge);
    }
    Ok(age)
}

// ---------- 携带数据的错误变体 ----------
#[derive(Debug)]
enum InputError {
    NotNumber(String), // 把出错的原始输入带上
    OutOfRange { input: u32, min: u32, max: u32 }, // 把输入值和合法范围带上，报错更清楚
}
impl fmt::Display for InputError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            InputError::NotNumber(s) => write!(f, "{s}不是有效数字"),
            InputError::OutOfRange { input, min, max } => {
                write!(f, "输入{input}超出范围:{min}~{max}")
            }
        }
    }
}
impl Error for InputError {}

fn check_input(input: &str) -> Result<u32, InputError> {
    // map_err：只转换错误部分，这里把 ParseIntError 换成带有原始输入的 NotNumber
    // 这里没有为 InputError 实现 From，所以用 map_err 手动转换，再用 ? 返回
    let input: u32 = input
        .parse()
        .map_err(|_| InputError::NotNumber(input.to_string()))?;

    // 【修正】原代码用 (1..150) 是左闭右开，实际合法范围是 1~149，
    // 但报错信息里写的是 1~150。改成 1..=150（闭区间）后才与提示一致
    if !(1..=150).contains(&input) {
        return Err(InputError::OutOfRange {
            input,
            min: 1,
            max: 150,
        });
    }
    Ok(input)
}

// 【补充】因为两个错误类型都实现了 Error，所以可以用 Box<dyn Error> 统一接收：
// ? 会自动把不同的错误类型转成 Box<dyn Error>
fn run(a: &str, b: &str) -> Result<(), Box<dyn Error>> {
    let age = check_age(a)?; // 可能返回 AgeError
    let value = check_input(b)?; // 可能返回 InputError
    println!("age={age}, value={value}");
    Ok(())
}

fn main() {
    // 使用 Debug 输出
    println!("{:?}", check_age("20")); // Ok(20)
    println!("{:?}", check_age("sa")); // Err(NotANumber)
    println!("{:?}", check_age("190")); // Err(TooLarge)

    // 使用 Display 输出（给用户看的友好信息）
    match check_age("abc") {
        Ok(age) => println!("{age}"),
        Err(e) => println!("{e}"), // 输入的不是数字
    }

    // 携带数据的错误
    match check_input("-1") {
        Ok(input) => println!("{input}"),
        Err(e) => println!("{e}"), // -1不是有效数字（u32 不能解析负数）
    }
    match check_input("200") {
        Ok(input) => println!("{input}"),
        Err(e) => println!("{e}"), // 输入200超出范围:1~150
    }

    // 统一错误类型
    if let Err(e) = run("30", "999") {
        println!("run 失败:{e}");
    }
    let _ = run("30", "50"); // 两个都合法，打印 age=30, value=50
}
