// ============================================================
// 第 12 课：结构体（struct）的基本使用
// ============================================================
// 结构体：把多个相关的数据打包成一个自定义类型，每个数据叫"字段"。

// 定义一个结构体
struct Student {
    name: String,
    age: u8,
    score: f64,
    graduated: bool,
}

// 使用 impl 块为结构体定义方法
impl Student {
    // 【关联函数】：第一个参数不是 self，不依赖某个具体实例
    // 通过 Student::say_hello() 调用（类似其他语言的静态方法，也常用来写构造函数）
    fn say_hello() {
        println!("Hello");
    }

    // 【方法】：第一个参数是 self，需要访问结构体实例的数据，通过 实例.方法() 调用
    // &self 表示"不可变借用自己"：只读，不会拿走所有权，也不会修改结构体
    fn get_info(&self) {
        println!("我的名字是:{}", self.name);
        println!("我的年龄是:{}", self.age);
    }

    // &mut self 表示"可变借用自己"：可以修改字段
    fn change_score(&mut self, number: f64) {
        self.score += number; // 【修正】原注释写"成绩增加10分"，实际是增加传入的 number 分
    }

    // self（没有 &）表示"获取所有权"：调用之后这个实例就被消耗掉了，不能再用
    fn consume(self) {
        println!("{}", self.name);
    }
}

fn main() {
    // 创建结构体实例：每个字段都必须赋值，顺序可以不同
    let student = Student {
        name: String::from("Tom"),
        age: 20,
        score: 85.0,
        graduated: false,
    };
    // 用 实例.字段 访问
    println!(
        "{} {} {} {}",
        student.name, student.age, student.score, student.graduated
    );

    // 调用关联函数：用 结构体名::函数名()
    Student::say_hello();

    // 调用方法：用 实例.方法()，Rust 会自动帮你加上 & 或 &mut
    student.get_info();

    // 如果调用的是 &mut self 的方法，这个实例必须用 let mut 声明
    let mut student_2 = Student {
        name: String::from("Amy"),
        age: 21,
        score: 73.0,
        graduated: false,
    };
    student_2.change_score(10.0);
    println!("score:{}", student_2.score); // 83

    student.consume(); // 所有权被转移进方法里，student 之后不能再使用了
    student_2.consume();
    // println!("{}", student.name); // 编译错误：student 已经被 consume 掉了
}
