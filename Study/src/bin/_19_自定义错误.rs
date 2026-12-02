// 自定义错误就是把这些不同来源的错误，统一成你自己的一个类型

use std::fmt;
use std::num::ParseIntError;
use std::error::Error;

// 使用enum定义错误
#[derive(Debug)] // 让它能用 {:?} 打印
enum AgeError {
    NotANumber,
    TooSmall,
    TooLarge
}
// 实现Display 让错误信息更友好
impl fmt::Display for AgeError {
    fn fmt(&self,f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            AgeError::NotANumber => write!(f,"输入的不是数字"),
            AgeError::TooSmall => write!(f,"年龄不能小于1"),
            AgeError::TooLarge => write!(f,"年龄不能大于120")
        }
    }
}
// 实现From 自定义错误转换
impl From<ParseIntError> for AgeError { // 表示给 AgeError 实现 From<ParseIntError>
    fn from(_: ParseIntError) -> Self { // ParseIntError 传入的原始错误
                                        // Self 当前实现的目标类型也就是 AgeError
        AgeError::NotANumber
    }
    // 实现了这个方法下面的 ? 会自动调用 AgeError::from(error) 就不需要手动转换了
}
// 实现Error 让错误类型能够融入标准错误处理体系 例如与其他错误类型组合、传递和使用
impl Error for AgeError {}
fn check_age(input:&str) -> Result<u32,AgeError> {
    let age: u32 = input.parse()?; // 将字符串转为u32
    if age < 1 {
        return Err(AgeError::TooSmall);
    }
    if age > 120 {
        return Err(AgeError::TooLarge);
    }
    Ok(age)
}



// 携带数据的错误变体
#[derive(Debug)]
enum InputError {
    NotNumber(String),
    OutOfRange {input: u32,min:u32,max:u32}
}
impl fmt::Display for InputError {
    fn fmt(&self,f:&mut fmt::Formatter) -> fmt::Result {
        match self {
            InputError::NotNumber(s) => write!(f,"{s}不是有效数字"),
            InputError::OutOfRange {input,min,max} => {
                write!(f,"输入{input}超出范围:{min}~{max}")
            }
        }
    }
}
impl Error for InputError {}
fn check_input(input:&str) -> Result<u32,InputError> {
    let input: u32 = input.parse().map_err(|_| InputError::NotNumber(input.to_string()))?;

    if !(1..150).contains(&input) {
        return Err(InputError::OutOfRange {input,min: 1,max :150});
    }
    Ok(input)
}


fn main() {
    // 使用Debug输出
    println!("{:?}",check_age("20"));
    println!("{:?}",check_age("sa"));
    println!("{:?}",check_age("190"));


    // 使用Display输出
    match check_age("abc") {
        Ok(age) => println!("{age}"),
        Err(e) => println!("{e}")
    }

    // 携带数据的错误
    match check_input("-1") {
        Ok(input) => println!("{input}"),
        Err(e) => println!("{e}")
    }

}