// 结构体

// 定义一个结构体
struct Student {
    name: String,
    age: u8,
    score: f64,
    graduated: bool,
}

// 使用 impl 为结构体定义方法
impl Student {
    fn say_hello() {
        println!("Hello");
    }

    // 如果一个方法需要访问结构体实例的数据 需要使用self
    fn get_info(&self) { // 它不会获取结构体的所有权 也不会通过这个引用修改结构体
        println!("我的名字是:{}",self.name);
        println!("我的年龄是:{}",self.age);
    }

    // 需要修改成员
    fn change_score(&mut self,number: f64) {
        self.score += number; // 成绩增加10分
    }

    // 直接获取所有权
    fn consume(self) {
        println!("{}",self.name);
    }

}


fn main() {
    // 使用结构体
    let student = Student {
        name: String::from("Tom"),
        age: 20,
        score: 85.0,
        graduated: false,
    };
    println!("{} {} {} {}",student.name,student.age,student.score,student.graduated);

    // 可以访问结构体中定义的方法
    Student::say_hello();

    student.get_info();

    // 如果使用mut的方法 调用方法的实例必须也是可变的
    let mut student_2 = Student {
        name: String::from("Amy"),
        age: 21,
        score: 73.0,
        graduated: false,
    };
    student_2.change_score(10.0);
    println!("score:{}",student_2.score);

    student.consume(); // 将所有权转移出去了 后续不能使用了
    student_2.consume();
    // println!("{}", student.name); // 编译错误
    
}