// 结构体中所有权问题

struct Student {
    name: String,
    age: u32
}


// 使用Clone复制结构体
#[derive(Clone)] // 表示让编译器自动为结构体实现 Clone
struct People {
    name: String,
    age: u32
}


fn main() {
    let student = Student {
        name: String::from("Tom"),
        age: 18
    };

    let student_2 = student;
    // println!("{}",student.name) // 编译错误
    println!("{},{}",student_2.name,student_2.age);
    // 因为 String 不实现 Copy 此时结构体的所有权发生移动 student_2获得结构体所有权 student 不再有效

    let people_1 = People {
        name: String::from("Alice"),
        age: 18
    };

    let people_2 = people_1.clone();
    println!("{}:{},{}:{}",people_1.name,people_1.age,people_2.name,people_2.age)

    // Clone 与 Copy 的区别
    // Copy表示复制时采用简单的按位复制语义 通常用于整数 浮点数 布尔等简单类型
    // Clone表示显式复制 可以指向更复杂的操作

    // 一个结构体想要实现 Copy，它的所有字段都必须实现 Copy
    
}