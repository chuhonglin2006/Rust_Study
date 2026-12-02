// 结构体中也可以保存引用

struct Student<'a> {
    name: &'a str, // 借用 只指向别人的数据 零拷贝 必须标注生命周期
    // 含义 Student的实例不能比指向name指向的数据活得更久

    //name: &'a str : 表示 name 保存的是一个字符串切片的引用，而不是一个 String
}

fn main() {
    let s = String::from("Tom");
    let stu_1 = Student{
        name: &s, // 获取s的引用 编译器自动将 &string类型转换为&str(解引用强制转换)
    };
    println!("{}",stu_1.name);
} // 到了这里 stu_1 先销毁 s后销毁

