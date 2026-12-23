// ============================================================================
// 第 36 课：错误处理进阶 —— Box<dyn Error>
// ============================================================================
// 一个函数里可能出现多种错误类型（io::Error、ParseIntError、自定义错误……），
// 但返回类型只能写一种。Box<dyn Error> 可以把它们统一起来。
//
// 【拆开理解】
//   Box<T>     智能指针，把数据放在堆上
//   dyn Error  任意一个实现了 std::error::Error 的类型（运行时才确定）
//
// ? 会通过 From 自动把具体错误装进 Box<dyn Error>。
// 缺点：调用者不容易知道具体是哪种错误。

mod one {
    /// 当我们编写一个复杂的函数 需要打开文件 读取内容 转换等 可能会产生多个错误
    /// 如果我们希望整个函数返回统一的错误类型 就可以使用 Box<dyn Error>
    /// Box<T> 是一种智能指针 将数据存储在堆上

    // ------------------------------------------------------------------------
    // 一、Box 回顾
    // ------------------------------------------------------------------------
    fn one_1() {
        // Box 的使用
        let a = Box::new(100);
        println!("{a}"); // Box<T> 实现了 Deref 和 Display，可以像普通值一样使用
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
        println!("{} {}",stu.name,stu.age); // 访问字段时会自动解引用
    }

    fn one_3() {
        // ------------------------------------------------------------------------
        // 二、dyn Trait（trait 对象）
        // ------------------------------------------------------------------------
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
        // 如果想让一个参数既能接收 Dog 也能接收 Cat，可以使用 trait object

        fn make_sound(animal:&dyn Animal) { // &dyn Animal：某个实现了 Animal 的类型的引用，不关心具体是哪种
            animal.speak();
        }
        let d = Dog; let c = Cat;

        make_sound(&d);
        make_sound(&c);
        // 这种机制叫做动态分发 程序运行时会根据实际对象 决定调用哪个类型的方法

        // Error 是标准库提供的一个 trait，实现它表示"这是一个标准错误类型"（要求先实现 Debug 和 Display）

        // 所以 dyn Error 表示：任何实现了 std::error::Error 的具体错误类型
    }

    // dyn Error 大小不固定，不能直接作为返回值，所以要放在 Box 里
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

    // ------------------------------------------------------------------------
    // 三、Box<dyn Error> 的使用
    // ------------------------------------------------------------------------
    /// Box<dyn Error>的使用
    fn two_1() -> Result<(),Box<dyn Error>> {
        Ok(())
        // 这个函数可能执行成功 也可能失败 成功返回Ok(()) 失败返回Err(...) 错误可以是任意实现了 Error trait的类型
    }

    // 这个函数里有两种错误，都靠 ? 自动转换
    fn two_2() -> Result<i32,Box<dyn Error>> {
        // 完整示例

        // 1.打开文件 可能产生 std::io::Error
        let mut file = File::open("hello.txt")?; // 读取第 31 课生成的 hello.txt
        // 2.创建字符串
        let mut content = String::new();
        // 3.读取内容 可能产生 std::io::Error
        file.read_to_string(&mut content)?;
        // 4.将字符串转为i32 可能产生 std::num::ParseIntError
        let number:i32 = content.trim().parse()?;
        // 5.返回结果
        Ok(number)
    }

    // 如果 hello.txt 还是第 31 课最后写入的 1~1000，这里会解析失败：
    // 错误:invalid digit found in string；文件不存在则是 io 错误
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

    // ------------------------------------------------------------------------
    // 四、手动创建
    // ------------------------------------------------------------------------
    fn two_3() -> Result<(),Box<dyn Error>> {
        // 手动创建 Box<dyn Error>
        let err = io::Error::new(
            io::ErrorKind::NotFound,"找不到指定的数据"
        );
        // 将具体错误装进Box
        Err(Box::new(err)) // 返回类型是 Box<dyn Error>，这里自动把 Box<io::Error> 转换过去
    }

    fn two_3_main() {
        if let Err(e) = two_3() {
            println!("错误:{e}");
        }
    }

    // ------------------------------------------------------------------------
    // 五、自定义错误
    // ------------------------------------------------------------------------
    fn two_4() {
        // 自定义错误
        #[derive(Debug)]
        enum AgeError {
            TooYoung,
            TooOld
        }

        // 实现 Display：决定 {e} 打印什么
        impl fmt::Display for AgeError {
            fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
                match self {
                    AgeError::TooYoung => write!(f,"年龄太小"),
                    AgeError::TooOld => write!(f,"年龄太大")
                }
            }
        }
        impl Error for AgeError {} // Debug + Display 都有了，空实现即可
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
