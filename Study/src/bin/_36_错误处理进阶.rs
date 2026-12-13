/// 错误处理进阶 Box thiserror
/// Box<dyn Error>	把不同错误类型统一成一个返回类型

mod one {
    /// 当我们编写一个复杂的函数 需要打开文件 读取内容 转换等 可能会产生多个错误
    /// 如果我们希望整个函数返回统一的错误类型 就可以使用 Box<dyn Error>
    /// Box<T> 是一种智能指针 将数据存储在堆上

    fn one_1() {
        // Box 的使用
        let a = Box::new(100);
        println!("{a}"); // Rust为 Box<T> 实现了相应解引用的行为 可以直接使用
    }

    fn one_2() {
        // Box 可以存储自定义结构体
        struct Stu {
            name:String,
            age:u32
        }
        let stu = Box::new(Stu { // 表示指向堆上Stu数据的智能指针
            name:String::from("张三"),
            age:20
        });
        println!("{} {}",stu.name,stu.age);
    }

    fn one_3() {
        // dyn Error 详解
        trait Animal {
            fn speak(&self);
        }
        struct Dog;
        struct Cat;
        impl Animal for Dog {
            fn speak(&self) {
                println!("汪汪");
            }
        }

        impl Animal for Cat {
            fn speak(&self) {
                println!("喵喵");
            }
        }
        // 如果我们像让一个变量同时接收 Dog和Cat 做出不同的反应 可以使用trait object

        fn make_sound(animal:&dyn Animal) { // 一个实现了 Animal trait 的具体类型，但暂时不关心它究竟是哪种类型
            animal.speak();
        }
        let d = Dog; let c = Cat;

        make_sound(&d);
        make_sound(&c);
        // 这种机制叫做动态分发 程序运行时会根据实际对象 决定调用哪个类型的方法


        // Error trait 是Rust提供的一个标准库  用来 表明这是一个标准错误类型

        // 所以 dyn Error 表示 : 任何实现了 std:error:Error 的具体错误类型
    }

    /// 所以 Box<dyn Error>指的是:无论函数内部产生什么标准错误只要它实现了Error trait就可以统一装进Box<dyn Error>中返回

    pub fn one_main() {
        one_1();
        one_2();
        one_3();

    }
}


mod two {
    use std::error::Error;
    use std::fs::File;
    use std::io;
    use std::io::Read;
    use std::fmt;
    use std::fmt::Formatter;

    /// Box<dyn Error>的使用
    fn two_1() -> Result<(),Box<dyn Error>> {
        Ok(())
        // 这个函数可能执行成功 也可能失败 成功返回Ok(()) 失败返回Err(...) 错误可以是任意实现了 Error trait的类型
    }

    fn two_2() -> Result<i32,Box<dyn Error>> {
        // 完整示例

        // 1.打开文件 可能产生 std::io::Error
        let mut file = File::open("hello.txt")?;
        // 2.创建字符串
        let mut content = String::new();
        // 3.读取内容 可能产生 std::io::Error
        file.read_to_string(&mut content)?;
        // 4.将字符串转为i32 可能产生 std::num::ParseIntError
        let number:i32 = content.trim().parse()?;
        // 5.返回结果
        Ok(number)
    }

    fn two_2_main() {
        match two_2() {
            Ok(number) => {
                println!("读取到的数字:{number}");
            }
            Err(e) => {
                println!("错误:{e}");
            }
        }
    }

    fn two_3() -> Result<(),Box<dyn Error>> {
        // 手动创建 Box<dyn Error>
        let err = io::Error::new(
            io::ErrorKind::NotFound,"找不到指定的数据"
        );
        // 将具体错误装进Box
        Err(Box::new(err))
    }

    fn two_3_main() {
        if let Err(e) = two_3() {
            println!("错误:{e}");
        }
    }

    fn two_4() {
        // 自定义错误
        #[derive(Debug)]
        enum AgeError {
            TooYoung,
            TooOld
        }

        impl fmt::Display for AgeError {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                match self {
                    AgeError::TooYoung => write!(f,"年龄太小"),
                    AgeError::TooOld => write!(f,"年龄太大")
                }
            }
        }
        impl Error for AgeError {}
        fn check_age(age:u32) -> Result<(),Box<dyn Error>> {
            if age < 18 {
                return Err(Box::new(AgeError::TooYoung)); // 自定义错误类型 实现了 std::error::Error
            }                                             // 就可以装进Box<dyn Error> 中了
            if age > 100 {
                return Err(Box::new(AgeError::TooOld));
            }
            Ok(())
        }
        if let Err(e) = check_age(15) {
            println!("错误:{e}");
        }
    }

    pub fn two_main() {
        two_1().unwrap();
        two_2_main();
        two_3_main();
        two_4();

    }
}





fn main() {
    one::one_main();
    two::two_main();
}