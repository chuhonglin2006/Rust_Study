/// thiserror库 : 帮我们更简单的规定错误类型 生成 Display Error等 trait



mod one {
    /// 基本使用
    use thiserror::Error;
    use std::fs::File;
    use std::{fs, io};
    use std::error::Error;

    fn one_1() {
        #[derive(Debug,Error)] // 省略手动编写Debug等相关实现
        enum MyError {
            #[error("发生了一个错误")] // 定义错误类型对应的显示信息
            SomeError,

            // 元组变体 使用 0 如果希望错误信息中包含具体的错误数据
            #[error("学生:{0}年龄不合法,当前为:{1}")] // 如果需要多个字段就依次使用数字
            InvalidAge(String,u32),

            // 结构体变体 使用字段名称
            #[error("学生:{name}的成绩不合法:{score}")]
            InvalidScore {
                name:String,
                score:i32
            },

            // 使用Debug输出
            #[error("学生信息错误:{name:?}")]
            InvalidName {
                name:String
            }
        }

        let error = MyError::SomeError;
        println!("{error}");

        let error = MyError::InvalidAge(String::from("张三"), 120);
        println!("{error}");

        let error = MyError::InvalidScore {
            name:String::from("李四"),
            score:200
        };
        println!("{error}");

        let error = MyError::InvalidName {
            name:String::from("王五")
        };
        println!("{error}");
    }

    fn one_2() {
        //  自动实现 From 配合 ?

        #[derive(Debug,Error)]
        enum AppError {
            #[error("操作失败")]
            Io(#[from] io::Error)
        }

        fn use_app() -> Result<File,AppError> {
            let file = File::open("1.txt")?;

            // 操作文件返回Result如果遇到Err thiserror会自动生成From转换为AppError::Io(err)

            Ok(file)
        }

        match use_app() {
            Ok(_) => println!("操作成功"),
            Err(e) => println!("{e}")
        }
    }

    fn one_3() {
        // source : 保留错误原因
        #[derive(Debug,Error)]
        enum AppError {
            #[error("读取信息失败")]
            ReadStu {
                #[source]
                error:io::Error
                // io::Error 是当前错误的底层原因
                // thiserror 会帮我们实现 std::error::Error 中的 source() 方法，使得调用者可以继续获取底层错误

            }
        }


        fn read_stu() -> Result<String,AppError> {
            let content = fs::read_to_string("1.txt").map_err(
                |e| AppError::ReadStu {
                    error:e
                })?;
            Ok(content)
        }

        match read_stu() {
            Ok(content ) => println!("{content}"),
            Err(e) => {
                println!("外层错误:{e}");

                // 获取底层错误
                if let Some(error) = e.source() {
                    println!("底层原因:{error}");
                }
            }
        }



    }

    fn one_4() {
        // 透明错误 : 直接将内部错误的 Display 信息和错误来源转发出去，不额外添加错误描述
        #[derive(Debug,Error)]
        enum AppError {
            #[error(transparent)] // 不额外包装一层显示文本 直接使用内部的显示信息 同时保留底层错误来源
            Io(#[from] io::Error)
        }

        fn read_file() -> Result<File,AppError> {
            let file = File::open("1.txt")?;
            Ok(file)
        }

        match read_file() {
            Ok(_) => println!("打开成功"),
            Err(e) => println!("操作失败:{e}")
        }
    }




    pub fn one_main() {
        one_1();
        one_2();
        one_3();
        one_4();

    }
}












fn main() {
    one::one_main();

}