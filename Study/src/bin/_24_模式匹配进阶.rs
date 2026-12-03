// ============================================================
// 第 24 课：模式匹配进阶
// ============================================================
// Rust 中的"模式匹配"可以完成很多事情：
//   - 判断数据属于哪一种情况
//   - 从元组、结构体、枚举中直接提取数据
//   - 判断数据是否满足额外条件
//   - 一边判断，一边给变量赋值
//   - 循环处理符合条件的数据
//   - 判断一个值是否符合某种模式

// ---------- 1. match 守卫 ----------
fn match_guard() {
    let score = 85;

    match score {
        // 这里可以分为两部分：
        //   1. n          : 把匹配到的值绑定给变量 n
        //   2. if n >= 90 : 额外判断 n 是否大于等于 90（这叫守卫）
        n if n >= 90 => {
            println!("优秀");
        }
        // 【补充】再加一个分支，让 85 能命中：
        n if n >= 80 => {
            println!("良好:{n}"); // 85 命中这里
        }
        // match 按照从上到下的顺序匹配，找到第一个"模式和守卫都满足"的分支就执行它，不再继续检查
        _ => {
            println!("其它");
        }
    }
}

// ---------- 2. 解构 ----------
// 直接从一个复杂的数据结构中，把里面的数据取出来，分别赋值给变量
fn deconstruction() {
    // 1) 元组解构
    let point = (10, 20);
    let (x, y) = point;
    println!("x={x},y={y}");
    // 使用 _ 可以忽略某个位置的数据，例如：let (a, _) = point; 只要第一个
    let (a, _) = point;
    println!("a={a}");

    // 2) 结构体解构
    struct Student {
        name: String,
        age: u32,
        score: u32,
    }
    let stu: Student = Student {
        name: String::from("张三"),
        age: 20,
        score: 90,
    };
    let Student { name, age, score } = stu; // 字段名同时就是新变量名
    println!("{name} {age} {score}");
    // 使用 .. 表示剩余字段不需要关心、直接忽略；也可以用 字段: 新名字 来改名
    // 【修正】原注释"不需要关系"为错别字，应为"不需要关心"
    let stu2 = Student {
        name: String::from("李四"),
        age: 21,
        score: 80,
    };
    let Student { name: n, .. } = stu2; // 只取 name，改名为 n，其余忽略
    println!("{n}");

    // 3) 枚举解构
    enum Message {
        Quit,
        Move { x: i32, y: i32 },
        Write(String),
        ChangeColor(i32, i32, i32),
    }
    let msg_1 = Message::Quit;
    let msg_2 = Message::Move { x: 10, y: 20 };
    let msg_3 = Message::Write(String::from("xxx"));
    let msg_4 = Message::ChangeColor(10, 20, 30);
    // 使用 match 解构：下面四个 match 的写法完全相同，只是演示每一种变体
    // 每个分支都能把变体里携带的数据取出来绑定成变量
    match msg_1 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move { x, y } => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r, g, b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_2 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move { x, y } => {
            println!("移动到{x},{y}"); // 命中
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r, g, b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_3 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move { x, y } => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}"); // 命中
        }
        Message::ChangeColor(r, g, b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_4 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move { x, y } => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r, g, b) => {
            println!("颜色改变:{r},{g},{b}"); // 命中
        }
    }
}

// ---------- 3. @ 绑定 ----------
fn bind() {
    let age = 20;
    match age {
        // 18..=30 是范围模式，匹配到之后用 n @ 把"匹配到的整个值"保存到变量 n 中
        // 如果不使用 @，范围模式本身匹配成功了，但是拿不到具体的年龄是多少
        n @ 18..=30 => {
            println!("18到30之间:{n}");
        }
        _ => {
            println!("其它");
        }
    }
}

// ---------- 4. while let ----------
// 只要模式匹配成功，就一直执行循环；模式不匹配时循环结束
fn while_let() {
    let mut value = Some(3);
    let mut num = 0;
    while let Some(n) = value {
        // value 是 Some 时进入循环，并把里面的值取出绑定为 n
        print!("{n} ");
        num += 1;
        if num == 5 {
            value = None; // 变成 None，下一次判断模式不匹配，循环结束
        }
    }
    println!(); // 3 3 3 3 3

    // 【补充】最经典的用法：不断从栈（Vec）里弹出元素，直到弹空（pop 返回 None）
    let mut stack = vec![1, 2, 3];
    while let Some(top) = stack.pop() {
        print!("{top} "); // 3 2 1
    }
    println!();
}

// ---------- 5. let else ----------
// 尝试通过模式匹配提取数据，如果匹配失败，就执行 else 中的代码，并且必须离开当前流程
// 好处：成功时变量直接在外层可用，不需要多嵌套一层 if let
fn let_else() {
    let value = Some(100);
    let Some(n) = value else {
        println!("没有值");
        return;
        // else 分支必须通过 return / break / continue 或 panic!() 等方式结束当前流程，
        // 不能正常执行到后面的代码
    };
    println!("{n}"); // 100，n 在这里直接可用
}

// ---------- 6. matches! 宏 ----------
// 判断一个值是否符合某种模式，最后返回 true 或 false
fn func() {
    let value = Some(10);
    println!("{}", matches!(value, Some(10))); // true
    println!("{}", matches!(value, Some(20))); // false
    println!("{}", matches!(value, None)); // false

    // 可以使用范围匹配
    let score = 85;
    let result = matches!(score, 60..=100);
    println!("{result}"); // true

    // 可以使用守卫
    let result = matches!(score, n if n > 90);
    println!("{result}"); // false
}

fn main() {
    match_guard();
    deconstruction();
    bind();
    while_let();
    let_else();
    func();
}
