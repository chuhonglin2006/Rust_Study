/// anyhow 是一个用于简化Rust程序错误处理的 三方crate



mod one {
    use anyhow::{anyhow, bail, ensure, Result,Context};
    use std::{fs, io};

    fn one_1() -> Result<String> {
        // 基本使用
        let s = fs::read_to_string("config.toml")?; // io::Error 自动转成 anyhow::Error
        Ok(s)
        // anyhow::Result<T> 就是 Result<T,anyhow::Error> 的别名
        // ? 是因为 任何实现了 std::error::Error + Send + Sync + 'static' 的类型都有From转换到anyhow::Error
    }

    fn one_2() {
        // 创建错误的三个宏
        fn check_age(age:i32) -> Result<()> {
            // ensure! : 条件不满足直接返回错误 返回 Err
            ensure!(age >= 0,"年龄:{age}不能为负数");

            if age > 150 {
                // bail! : 直接return Err(anyhow!(...))
                bail!("年龄:{age}不合理")
            }
            Ok(())
        }

        fn make_err() -> anyhow::Error {
            // anyhow! : 构造一个错误值 但是不返回
            anyhow!("出错了")
        }

        println!("check_age_1结果");
        let error = check_age(-1);
        println!("{:?}",error);

        println!("check_age_2结果");
        let error = check_age(200);
        println!("{:?}",error);

        println!("make_error结果");
        let error = make_err();
        println!("{:?}",error);
    }

    fn one_3() {
        // Context : 添加说明

        fn load(path:&str) -> Result<String> {
            fs::read_to_string(path).with_context(|| format!("读取配置文件失败:{path}"))
        }

        fn run() -> Result<()> {
            let text = load("app.toml").context("初始化应用失败")?;
            let port:u16 = text.trim().parse().context("端口号不是有效数子")?;
            println!("{port}");
            Ok(())
        }

        let result = run();

        // context("...") 总会构造这个上下文
        // .with_context(|| ...):惰性,只有出错时才执行闭包,需要 format! 时优先用它,避免正常路径上无谓的分配
        // Context 对 Result 和 Option 都能用:option.context("值不存在")? 会把 None 变成错误


        // 打印错误的三种方式

        match result {
            Ok(_) => println!("读取成功"),
            Err(e) => {
                println!("{e}"); // 只显示最外层 : 初始化应用失败
                println!("{:#}",e); // 单行显示整条链
                // println!("{:?}",e); // 全部显示

                // 手动遍历
                for cause in e.chain() {
                    eprintln!("原因:{cause}");
                }
                let root = e.root_cause(); // 最底层的原始错误
                println!("{root}");

                // 向下转型
                if let Some(io_err) = e.downcast_ref::<io::Error>() {
                    if io_err.kind() == io::ErrorKind::NotFound {
                        println!("文件不存在");
                    }
                }

            }
        }







    }

    


    pub fn one_main() {
        println!("one_1结果:");
        let cfg = one_1();
        println!("{:?}",cfg);

        println!("one_2结果");
        one_2();

        println!("one_3结果");
        one_3();

    }
}




























fn main() {
    one::one_main();
}