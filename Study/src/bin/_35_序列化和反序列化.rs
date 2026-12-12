/// 序列化 : 将Rust中的数据转为其它格式 例如 Json 字符串
/// 反序列化 : 将 Json 等数据格式转回Rust中的数据类型


mod one {
    use serde::Serialize;
    use serde_json;

    use serde::Deserialize;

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
        // to_string : 和 to_string_pretty 一样 只是格式不一样
    }

    fn one_2() {
        // 反序列化
        #[derive(Debug,Deserialize)] // 让Student具备反序列化的能力
        struct Student {
            _name: String,
            _age: u32,
            _score: f64,
        }
        let json = r#"{
                            "name": "张三",
                            "age": 18,
                            "score": 95.5
                            }"#;

        let stu:Student = serde_json::from_str(json).unwrap(); // 将Json字符串解析为 Rust数据
        println!("{:?}",stu);
    }

    pub fn one_main() {
        one_1();
        one_2();
    }

}

mod two {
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

    fn write_info(name:String,age:u32,score:f64) -> Result<(),Box<dyn std::error::Error>> {
        use Student;
        let stu = Student {
            name,age,score
        };

        // 序列化
        let json = serde_json::to_string_pretty(&stu)?;

        // 保存到文件
        fs::write("_35_info.json",&json)?;

        println!("保存成功:{json}");
        Ok(())
    }

    fn read_info() -> Result<(),Box<dyn std::error::Error>> {
        use Student;

        // 读取文件
        let content = fs::read_to_string("_35_info.json")?;

        // 反序列化
        let info:Student = serde_json::from_str(&content)?;
        println!("name:{} age:{} score:{}",info.name,info.age,info.score);
        Ok(())
    }

    pub fn two_main() {
        write_info(String::from("张三"), 20, 90.0).expect("读取失败");
        read_info().expect("读取失败");
    }
}
















fn main() {
    one::one_main();
    two::two_main();
}