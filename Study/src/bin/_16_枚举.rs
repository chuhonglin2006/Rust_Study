// ============================================================
// 第 16 课：枚举（enum）与 match
// ============================================================
// enum  ：定义一种类型，这种类型的值只能是"若干种情况"中的一种
// match ：根据不同的情况执行不同的代码
// Option：Rust 标准库提供的枚举，用于表示一个值"可能存在，也可能不存在"（见第 17 课）
//
// Rust 的枚举比其他语言强大：不仅能表示简单的状态，
// 还能让每个"变体"携带不同类型、不同数量的数据。

// 创建一个枚举，里面每一项叫"变体"
enum Message {
    Quit,                    // 不带数据
    Move { x: i32, y: i32 }, // 携带两个具名字段（像结构体）
    Writer(String),          // 携带一个 String
    ChangeColor(i32, i32, i32), // 携带 3 个 i32（像元组）
}

// 枚举也可以像结构体一样用 impl 定义方法
impl Message {
    fn call(&self) {
        // match 必须"穷尽"所有可能，漏掉任何一个变体，编译器都会报错
        match self {
            Message::Quit => {
                println!("退出")
            }
            // 从变体里把数据取出来，绑定到变量 x、y（这里 self 是引用，所以 x、y 也是引用）
            Message::Move { x, y } => {
                println!("移动到:{x},{y}")
            }
            Message::Writer(text) => {
                println!("写入:{text}")
            }
            Message::ChangeColor(x, y, z) => {
                println!("颜色改变:{x},{y},{z}")
            }
        }
    }
}

fn main() {
    // ---------- 使用枚举 ----------
    // 创建枚举值：枚举名::变体名
    let quit = Message::Quit;
    let move_1 = Message::Move { x: 10, y: 20 };
    let writer = Message::Writer(String::from("Hello"));
    let change = Message::ChangeColor(255, 0, 0);

    // 调用枚举中定义的方法（同一行写多条语句，用分号隔开）
    quit.call();
    move_1.call();
    writer.call();
    change.call();

    // ---------- match 表达式 ----------
    let num = 2;
    match num {
        1 => println!("数字为1"),
        2 => println!("数字为2"), // 命中这一条，后面的分支不会再检查
        3 => println!("数字为3"),
        4 => println!("数字为4"),
        5 => println!("数字为5"),
        _ => println!("其它数字"), // _ 是通配符，匹配剩余的任意情况（相当于 default）
    };

    // ---------- match 可以提取枚举中的数据 ----------
    let msg = Message::Writer(String::from("Rust"));
    match msg {
        Message::Quit => {
            println!("程序退出")
        }
        Message::Move { x, y } => {
            println!("移动到:{x},{y}")
        }
        Message::Writer(text) => {
            println!("消息:{text}") // 这里的 text 是一个"模式绑定变量"
            // 当匹配到 Message::Writer(String::from("Rust")) 时，
            // Rust 会把里面的 String 数据绑定（移动）到 text 上
            // 【修正】原注释写的是 Message::Write(String::from("Hello Rust")),
            // 与代码里的变体名 Writer 和内容 "Rust" 不一致，这里已对应
        }
        Message::ChangeColor(x, y, z) => {
            println!("颜色改变为:{x},{y},{z}")
        }
    };

    // ---------- match 中的多个模式 ----------
    let num = 3;
    match num {
        // 用 | 表示"或"：多个值执行相同的代码
        1 | 2 | 3 => {
            println!("在1到3之间")
        }
        // 范围模式：4..=10 是闭区间 [4, 10]（包含两端）
        4..=10 => {
            println!("4到10之间")
        }
        _ => {
            println!("其它数字")
        }
    };

    // ---------- match 本身是表达式，可以返回值 ----------
    // 注意：每个分支返回的类型必须一致（这里都是 &str）
    let result = match num {
        1 => "周一",
        2 => "周二",
        3 => "周三",
        _ => "其它",
    };
    println!("{result}"); // 周三

    // ---------- match 与引用 ----------
    // 在函数内部也可以临时定义枚举
    enum Messages {
        Writer(String),
    }
    let msg_1 = Messages::Writer(String::from("Hello"));
    match &msg_1 {
        // 匹配 msg_1 的"引用"，这样匹配时不会移动 msg_1 里面的 String
        Messages::Writer(text) => {
            println!("{text}"); // 这里 text 的类型是 &String
        } // 如果写成 match msg_1（不加 &），由于 String 没实现 Copy，
          // 数据会被移动到 text 里，导致原来的 msg_1 不能继续使用
    };
    println!("继续使用msg_1"); // 因为只是借用，msg_1 依然有效

    // ---------- match 守卫（guard）----------
    // 在匹配分支后面用 if 添加额外条件
    let num = 10;
    match num {
        // 【修正】原注释"第匹配成功"为错别字，应为"都匹配成功"：
        // 这里的 x 可以匹配任意值，并把 num 的值绑定到变量 x，
        // 然后再用 if 判断额外条件，条件为 true 才算真正命中这个分支
        x if x > 100 => {
            println!("大于100")
        }
        x if x > 50 => {
            println!("大于50");
        }
        x if x > 0 => {
            println!("大于0"); // num=10，命中这一条
        }
        _ => {
            // 【修正】能走到这里的是 0 和负数，所以应该是"小于等于0"，而不是"小于0"
            println!("小于等于0")
        }
    };
}
