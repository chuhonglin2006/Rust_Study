/// 错误处理进阶 Box thiserror anyhow
/// Box<dyn Error>	把不同错误类型统一成一个返回类型
/// thiserror	方便地定义结构清晰、可供调用者识别的错误类型

mod one {
    /// Box<dyn Error> : 标准库自带的 万能错误
    use std::error::Error;
    use std::fs;
    
    fn read_number(path:&str) -> Result<i32,Box<dyn Error>> {
        // 任何实现了 Error 的类型 E 都能 From 成 Box<dyn Error>
        let s = fs::read_to_string(path)?; // io::Error → Box<dyn Error>
        let n = s.trim().parse::<i32>()?; // ParseIntError    → Box<dyn Error>
        Ok(n)
        // 两个不同的错误类型，一个返回类型，不需要手写任何 From
    }

    pub fn one_main() {
        let result = read_number("hello.txt").expect("读取失败");
        println!("{result}");
    }
}

mod two {
    /// thiserror
    use thiserror::Error;

    #[derive(Debug, Error)]
    pub enum MyError {
        #[error("读取文件失败: {0}")]
        Io(#[from] std::io::Error),

        #[error("解析数字失败: {0}")] // 使用 #[error("....")] 格式化消息详解
        Parse(#[from] std::num::ParseIntError),
    }

    fn read_number(path: &str) -> Result<i32, MyError> {
        let s = std::fs::read_to_string(path)?;  // io::Error → MyError::Io
        let n = s.trim().parse::<i32>()?;        // ParseIntError → MyError::Parse
        Ok(n)
    }

    pub fn two_main() {
        let result = read_number("hello.txt").expect("读取失败");
        println!("{result}");
    }
}




fn main() {
    one::one_main();
    two::two_main();

}