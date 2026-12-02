// Rust中的 模式匹配 可以完成很多事情
// 判断数据属于哪一种情况
// 从元组、结构体、枚举中直接提取数据
// 判断数据是否满足额外条件
// 一边判断，一边给变量赋值
// 循环处理符合条件的数据
// 判断一个值是否符合某种模式


// 1.match守卫
fn match_guard() {
    let score = 85;

    match score {
        n if n >= 90 => { // 这里可以分为两部分
            // 1. n : 将匹配到的值绑定给n
            // 2. if n >= 90 表示额外判断n是否大于等于90
            println!("优秀");
        }
        // match 按照从上到下的顺序进行匹配，找到第一个满足模式和守卫条件的分支后就会执行它，不再继续检查
        _ => {
            println!("其它");
        }
    }
}


// 2. 解构 直接从一个复杂的数据结构中，把里面的数据取出来，分别赋值给变量
fn deconstruction() {
    // 1.元组解构
    let point = (10,20);
    let (x,y) = point;
    println!("x={x},y={y}");
    // 使用 _ 可以忽略某个位置的数据

    // 2.结构体解构
    struct Student {
        name:String,
        age:u32,
        score:u32
    }
    let stu:Student = Student{
        name:String::from("张三"),
        age:20,
        score:90
    };
    let Student {name,age,score} = stu;
    println!("{name} {age} {score}");
    // 使用 .. 表示剩余字段不需要关系 忽略

    // 3.枚举解构
    enum Message {
        Quit,
        Move {x:i32,y:i32},
        Write(String),
        ChangeColor(i32,i32,i32),
    }
    let msg_1 = Message::Quit;
    let msg_2 = Message::Move {x:10,y:20};
    let msg_3 = Message::Write(String::from("xxx"));
    let msg_4 = Message::ChangeColor(10,20,30);
    // 使用match解构
    match msg_1 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move {x,y} => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r,g,b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_2 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move {x,y} => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r,g,b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_3 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move {x,y} => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r,g,b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
    match msg_4 {
        Message::Quit => {
            println!("退出");
        }
        Message::Move {x,y} => {
            println!("移动到{x},{y}");
        }
        Message::Write(text) => {
            println!("写入:{text}");
        }
        Message::ChangeColor(r,g,b) => {
            println!("颜色改变:{r},{g},{b}");
        }
    }
}


// 3.@绑定
fn bind() {
    let age = 20;
    match age {
        n @ 18..=30 => { // 匹配18到30之间的数 将匹配到的整个值保存到变量n中
            // 如果不使用 @ 也能 但是拿不到匹配的年龄
            println!("18到30之间:{n}");
        }
        _ => {
            println!("其它");
        }
    }
}


// 4.while let 只要模式匹配成功，就一直执行循环
fn while_let() {
    let mut value = Some(3);
    let mut num = 0;
    while let Some(n) = value {
        print!("{n} ");
        num += 1;
        if num == 5 {
            value = None;
        }
    }
    println!();
}


// 5.let else  尝试通过模式匹配提取数据，如果匹配失败，就执行 else 中的代码，并且必须离开当前流程
fn let_else() {
    let value = Some(100);
    let Some(n) = value else {
        println!("没有值");
        return;
        // else分支必须通过return break continue或panic!()等方式结束当前流程不能正常执行到后面的代码
    };
    println!("{n}");
}


// 6.matches! 宏 判断一个值是否符合某种模式，最后返回 true 或 false
fn func() {
    let value = Some(10);
    println!("{}",matches!(value,Some(10)));
    println!("{}",matches!(value,Some(20)));
    println!("{}",matches!(value,None));

    // 可以范围匹配
    let score = 85;
    let result = matches!(score,60..=100);
    println!("{result}");

    // 可以使用守卫
    let result = matches!(score,n if n > 90);
    println!("{result}");
}

fn main() {
    match_guard();
    deconstruction();
    bind();
    while_let();
    let_else();
    func();
}