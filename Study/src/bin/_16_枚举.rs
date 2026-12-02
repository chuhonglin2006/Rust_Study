// enum：定义一种类型，这种类型可以有多个不同的取值情况
// match：根据不同的情况执行不同的代码
// Option：Rust 标准库提供的枚举，用于表示一个值可能存在，也可能不存在

// Rust 的枚举不仅可以存储简单的状态，还可以让每个枚举变体携带不同的数据

// 创建一个枚举
enum Message {
    Quit, // 不带数据
    Move {x: i32,y: i32}, // 携带两个字段
    Writer (String), // 携带一个String
    ChangeColor (i32,i32,i32) // 携带3个i32
}

// 枚举也可以定义方法
impl Message {
    fn call(&self) {
        match self {
            Message::Quit => {
                println!("退出")
            }
            Message::Move {x,y} => {
                println!("移动到:{x},{y}")
            }
            Message::Writer(text) => {
                println!("写入:{text}")
            }
            Message::ChangeColor(x,y,z) => {
                println!("颜色改变:{x},{y},{z}")
            }
        }
    }
}



fn main() {
    // 使用枚举
    let quit = Message::Quit;
    let move_1 = Message::Move {x:10,y:20};
    let writer = Message::Writer(String::from("Hello"));
    let change = Message::ChangeColor(255,0,0);

    // 调用枚举中的方法
    quit.call(); move_1.call(); writer.call(); change.call();


    // match表达式
    let num = 2;
    match num {
        1 => println!("数字为1"),
        2 => println!("数字为2"),
        3 => println!("数字为3"),
        4 => println!("数字为4"),
        5 => println!("数字为5"),
        _ => println!("其它数字") // 匹配剩余任意情况
    };

    // match可以提取枚举中的数据
    let msg = Message::Writer(
        String::from("Rust")
    );
    match msg {
        Message::Quit => {
            println!("程序退出")
        }
        Message::Move {x,y} => {
            println!("移动到:{x},{y}")
        }
        Message::Writer(text) => {
            println!("消息:{text}") // 这里的text是一个模式绑定变量
            // 匹配到 Message::Write(String::from("Hello Rust"))时
            // Rust会将里面的String数据绑定到text上
        }
        Message::ChangeColor(x,y,z) => {
            println!("颜色改变为:{x},{y},{z}")
        }
    };

    // match中的多个模式 可以让多个值执行相同的代码
    let num = 3;
    match num {
        // 多个值
        1 | 2 | 3 => {
            println!("在1到3之间")
        }
        // 范围
        4..=10 => { // [4,10]
            println!("4到10之间")
        }
        _ => {
            println!("其它数字")
        }
    };

    // match为表达式 可以返回值
    let result = match num {
        1 => "周一",
        2 => "周二",
        3 => "周三",
        _ => "其它"
    };
    println!("{result}");


    // match与引用
    enum Messages {
        Writer(String)
    }
    let msg_1 = Messages::Writer(
        String::from("Hello")
    );
    match &msg_1 { // 表示匹配 msg 的引用 这样匹配时不会移动 msg 中的 String
        Messages::Writer(text) => {
            println!("{text}");
        }
        // 由于String不实现Copy 匹配时可能将其中的数据移动到text中 导致原来的msg_1 不能继续使用

    };
    println!("继续使用msg_1");

    // match守卫 在匹配分支中添加额外条件
    let num = 10;
    match num {
        x if x > 100 => { // 表示 无论num是什么值 第匹配成功 并且将 num的值绑定到变量 x
            println!("大于100")
        }
        x if x > 50 => {
            print!("大于50");
        }
        x if x > 0 => {
            print!("大于0");
        }
        _ => {
            println!("小于0")
        }
    };
}