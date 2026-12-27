// ============================================================
// 第 13 课：结构体中的所有权问题（移动 / Clone / Copy）
// ============================================================

// 一个普通结构体：里面有 String，所以【不能】被自动复制，赋值时是"移动"
struct Student {
    name: String,
    age: u32,
}

// 使用 Clone 复制结构体
#[derive(Clone)] // 这一行表示：让编译器自动为结构体实现 Clone（生成 clone 方法）
struct People {
    name: String,
    age: u32,
}

fn main() {
    let student = Student {
        name: String::from("Tom"),
        age: 18,
    };

    let student_2 = student; // 结构体整体被"移动"给 student_2
                             // println!("{}", student.name) // 编译错误：student 已经失效
    println!("{},{}", student_2.name, student_2.age);
    // 原因：String 没有实现 Copy，所以整个结构体的所有权发生移动，
    // student_2 获得所有权，student 不再有效

    // ---------- 用 clone 显式复制 ----------
    let people_1 = People {
        name: String::from("Alice"),
        age: 18,
    };

    let people_2 = people_1.clone(); // 深拷贝一份，people_1 依然可用
    println!(
        "{}:{},{}:{}",
        people_1.name, people_1.age, people_2.name, people_2.age
    );

    // ---------- Clone 与 Copy 的区别 ----------
    // Copy ：复制时采用简单的"按位复制"，是【隐式】的（赋值时自动发生，不需要写 .clone()），
    //        通常用于整数、浮点数、布尔等简单类型
    // Clone：【显式】复制（必须手动调用 .clone()），可以执行更复杂的操作（如在堆上重新分配内存）

    // 一个结构体想要实现 Copy，它的所有字段都必须实现 Copy（并且还需要同时实现 Clone）
    // 【补充】例如下面这个只含整数的结构体可以 Copy：
    #[derive(Copy, Clone)]
    struct Point {
        x: i32,
        y: i32,
    }
    let p1 = Point { x: 1, y: 2 };
    let p2 = p1; // 因为是 Copy，这里是复制而不是移动
    println!("{},{} {},{}", p1.x, p1.y, p2.x, p2.y); // p1 依然可用
}
