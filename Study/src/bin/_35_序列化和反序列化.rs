// ============================================================================
// 第 35 课：序列化和反序列化（serde）
// ============================================================================
// 序列化  ：Rust 数据 -> 其它格式（例如 JSON 字符串）
// 反序列化：JSON 等格式 -> Rust 数据类型
//
// 【需要的依赖（Cargo.toml）】
//   serde      = { version = "1", features = ["derive"] }
//   serde_json = "1"
// serde 提供 Serialize / Deserialize 两个 trait，serde_json 负责 JSON 格式。

mod one {
    use serde::Serialize;
    use serde_json;

    use serde::Deserialize;

    // ------------------------------------------------------------------------
    // 一、序列化
    // ------------------------------------------------------------------------
    fn one_1() {
        // 序列化

        #[derive(Serialize)] // 当我们给结构体添加了 Serialize 编译器会自动为这个结构体实现 Serialize的 Trait
        struct Student {
            name:String,
            age:u32,
            score:f64
        }

        let stu = Student {
            name: String::from("张三"),
            age:20,
            score:95.0
        };

        let json = serde_json::to_string_pretty(&stu).unwrap(); // 将结构体转为 Json
        println!("{json}");

        let json = serde_json::to_string(&stu).unwrap();
        println!("{json}");

        // to_string_pretty : 接收一个引用 不会拿走所有权 返回 Result
        // to_string 输出紧凑的一行；to_string_pretty 带换行和缩进，适合给人看
    }

    fn one_2() {
        // ------------------------------------------------------------------------
        // 二、反序列化
        // ------------------------------------------------------------------------
        // 反序列化
        #[derive(Debug,Deserialize)] // 让Student具备反序列化的能力
        struct Student {
            name: String,
            age: u32,
            score: f64,
        }
        // r#"..."# 是原始字符串，里面的双引号不需要转义
        let json = r#"{
                            "name": "张三",
                            "age": 18,
                            "score": 95.5
                            }"#;

        // 缺少字段、类型对不上、JSON 格式错误都会返回 Err
        // 多出来的未知字段默认忽略
        let stu:Student = serde_json::from_str(json).unwrap(); // 将Json字符串解析为 Rust数据
        println!("{:?}",stu);
    }

    pub fn one_main() {
        one_1();
        one_2();
    }

}

mod two {
    // ------------------------------------------------------------------------
    // 三、练习：保存到文件再读回来
    // ------------------------------------------------------------------------
    /// 序列化与反序列化的练习
    use serde::{Serialize,Deserialize};
    use serde_json;
    use std::fs;

    #[derive(Debug,Serialize,Deserialize)]
    struct Student {
        name:String,
        age:u32,
        score:f64
    }

    fn write_info(name:String,age:u32,score:f64) -> Result<(),Box<dyn std::error::Error>> { // Box<dyn Error> 让序列化错误和文件错误都能用 ? 返回
        use Student; // 这一行可以省略：Student 在当前模块中本来就可见
        let stu = Student {
            name,age,score
        };

        // 序列化
        let json = serde_json::to_string_pretty(&stu)?;

        // 保存到文件
        fs::write("_35_info.json",&json)?; // 会覆盖原有文件

        println!("保存成功:{json}");
        Ok(())
    }

    fn read_info() -> Result<(),Box<dyn std::error::Error>> {
        use Student; // 同上，可以省略

        // 读取文件
        let content = fs::read_to_string("_35_info.json")?;

        // 反序列化
        let info:Student = serde_json::from_str(&content)?;
        println!("name:{} age:{} score:{}",info.name,info.age,info.score); // score 是 90.0，用 {} 打印时显示为 90
        Ok(())
    }

    pub fn two_main() {
        // write_info 失败时的提示写成"保存失败"更准确
        write_info(String::from("张三"), 20, 90.0).expect("读取失败");
        read_info().expect("读取失败");
    }
}

fn main() {
    one::one_main();
    two::two_main();
}
