// ============================================================================
// 第 39 课：thiserror —— 更省事地定义错误类型
// ============================================================================
// 第 36 课里自定义错误要手写 Display 和 impl Error，thiserror 可以自动生成。
//
// 依赖（Cargo.toml）：thiserror = "2"
//
// 【常用属性】
//   #[error("...")]        生成 Display 的内容，可以引用字段
//   #[from]                自动实现 From，配合 ? 使用（同时也是 source）
//   #[source]              标记底层原因
//   #[error(transparent)]  直接转发内部错误的 Display 和 source
//
// 适合场景：写库，或调用者需要按错误种类分别处理。

mod one {
    use thiserror::Error; // Error 派生宏
    use std::fs::File;
    use std::{fs, io};
    use std::error::Error; // std 的 Error trait，调用 source() 时需要；和上面的派生宏同名但不冲突

    // ------------------------------------------------------------------------
    // 一、#[error] 定义错误信息
    // ------------------------------------------------------------------------
    fn one_1() {
        #[derive(Debug,Error)] // derive(Error) 自动生成 Display 和 Error 实现（Debug 由 derive(Debug) 生成）
        enum MyError {
            #[error("发生了一个错误")] // 定义错误类型对应的显示信息
            SomeError,

            // 元组变体 使用 数字 如果希望错误信息中包含具体的错误数据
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
        // ------------------------------------------------------------------------
        // 二、#[from] 自动转换
        // ------------------------------------------------------------------------
        //  自动实现 From 配合 ?

        #[derive(Debug,Error)]
        enum AppError {
            #[error("操作失败")]
            Io(#[from] io::Error)
        }

        fn use_app() -> Result<File,AppError> {
            let file = File::open("1.txt")?; // 打开失败时，? 通过 From 把 io::Error 转成 AppError::Io

            // From 实现是 #[from] 在编译期生成的

            Ok(file)
        }

        match use_app() {
            Ok(_) => println!("操作成功"),
            Err(e) => println!("{e}")
        }
    }

    fn one_3() {
        // ------------------------------------------------------------------------
        // 三、#[source] 保留错误原因
        // ------------------------------------------------------------------------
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
            let content = fs::read_to_string("1.txt").map_err( // 这里没有 #[from]，所以要用 map_err 手动转换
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
                if let Some(error) = e.source() { // source() 返回 Option<&dyn Error>
                    println!("底层原因:{error}");
                }
            }
        }

    }

    fn one_4() {
        // ------------------------------------------------------------------------
        // 四、transparent 透明错误
        // ------------------------------------------------------------------------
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

    // 本程序里 1.txt 不存在时，后三个例子都会走错误分支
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
