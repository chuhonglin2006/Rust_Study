// ============================================================
// 第 28 课：Trait（特征）
// ============================================================
// Trait：定义"一组类型应该具备的行为"（类似其他语言里的"接口"）。
// 不同的类型可以各自实现同一个 trait，之后就能用统一的方式调用它们。

struct Student {
    name: String,
}
struct Teacher {
    name: String,
}

// ---------- 1. trait 的基本使用 ----------
mod trait_1 {
    use crate::{Student, Teacher};

    trait Intro1 {
        // 定义一个 trait
        // 【修正】原来写成 fn intro1(&self) {}（带空方法体），变成了"默认实现"，
        // 实现者可以忘了重写也不会报错。想要"必须由各类型自己实现"，
        // 应该只写函数签名、以分号结尾（没有方法体），这样漏实现编译器会报错
        fn intro1(&self);
    }

    // impl 特征名 for 类型名：为某个类型实现这个 trait
    impl Intro1 for Student {
        fn intro1(&self) {
            println!("我是学生:{}", self.name);
        }
    }
    impl Intro1 for Teacher {
        fn intro1(&self) {
            println!("我是老师:{}", self.name);
        }
    }

    pub fn func_1() {
        let stu = Student { name: String::from("小明") };
        let tea = Teacher { name: String::from("小红") };
        stu.intro1(); // 同一个方法名，不同类型有不同的行为
        tea.intro1();
    }
}

// ---------- 2. Trait 与泛型 ----------
// 如果希望一个函数能接收不同类型的结构体并输出不同的结果，就要把泛型和 trait 结合起来
mod trait_2 {
    use crate::{Student, Teacher};

    trait Intro2 {
        fn intro2(&self); // 【修正】同上，去掉空方法体，改为必须实现
    }
    impl Intro2 for Student {
        fn intro2(&self) {
            println!("我是学生:{}", self.name);
        }
    }
    impl Intro2 for Teacher {
        fn intro2(&self) {
            println!("我是老师:{}", self.name);
        }
    }
    // <T: Intro2>：接收任意类型 T，但这个类型必须实现了 Intro2
    // 这样函数里才能放心地调用 person.intro2()
    fn intro2_person<T: Intro2>(person: T) {
        person.intro2();
    }
    pub fn func_2() {
        let stu = Student { name: String::from("小明") };
        let tea = Teacher { name: String::from("小红") };
        intro2_person(stu); // 注意：这里是按值传入，stu 的所有权被移进函数，之后不能再用
        intro2_person(tea);
        // 如果想传入后还能继续用，可以把参数改成引用：fn intro2_person<T: Intro2>(person: &T)
    }
}

// ---------- 3. 默认方法 ----------
mod trait_3 {
    use crate::{Student, Teacher};

    // 如果某个方法对于大多数类型都可以使用相同的实现，就可以直接在 trait 中写出方法体（默认实现）
    trait Intro3 {
        // 默认方法：实现者不重写就用这份
        fn intro3(&self) {
            // 【修正】原注释"默认方法可以访问 self 但是要添加一个方法并且重写"说得不清楚：
            // trait 里并不知道实现它的结构体有哪些字段，所以默认方法不能直接写 self.name。
            // 正确做法是：在 trait 里再声明一个"必须实现"的方法 name()，
            // 让每个类型自己返回名字，默认方法再通过 self.name() 来使用它
            println!("大家好:{}", self.name());
        }
        fn name(&self) -> &str; // 必须实现的方法（只有签名）
    }

    // 下面两个类型只需要实现 name()，intro3 直接使用默认实现
    impl Intro3 for Student {
        fn name(&self) -> &str {
            &self.name
        }
    }

    impl Intro3 for Teacher {
        fn name(&self) -> &str {
            &self.name
        }
    }

    pub(crate) fn func_3() {
        let a = Student { name: String::from("小明") };
        let b = Teacher { name: String::from("小红") };
        a.intro3(); // 大家好:小明
        b.intro3(); // 大家好:小红
    }
}

// ---------- 4. impl Trait 作为函数参数 ----------
mod trait_4 {
    use crate::Student;

    trait Intro4 {
        fn intro4(&self); // 【修正】同上，去掉空方法体
    }

    impl Intro4 for Student {
        fn intro4(&self) {
            println!("我是学生:{}", self.name);
        }
    }

    // impl Intro4 是 <T: Intro4> 的简写形式：表示"任意实现了 Intro4 的类型"
    // 简单场景下写起来更短
    fn intro4_person(person: impl Intro4) {
        person.intro4();
    }

    pub fn func_4() {
        intro4_person(Student { name: String::from("小明") });
    }
}

// ---------- 5. Trait 约束 ----------
mod trait_5 {
    use std::fmt::Display;

    // 在使用泛型时，限制这个泛型类型"必须实现了某个 trait"
    // 泛型 T 可以是任何类型，编译器不知道它能做什么，所以不能随便使用它的功能
    fn show<T: Display>(value: T) {
        // 【修正】原注释说"编译器不知道T实现了println方法"不太准确：
        // println!("{value}") 需要 value 能用 {} 格式化，也就是实现了 Display。
        // 如果不加 Display 约束，编译器无法确定 T 能不能这样打印，会报错
        println!("{value}");
    } // 加上 Display 约束，就是告诉编译器：T 一定实现了 Display，可以放心打印

    // 如果想让一个函数既能做这件事、又能做那件事，可以用 + 要求同时实现多个 trait
    // （这里 Display 在函数体里其实没用到，只是演示多重约束的写法）
    fn max<T: Display + PartialOrd>(a: T, b: T) -> T {
        if a > b {
            a
        } else {
            b
        }
    }

    pub fn func_5() {
        show("10"); // &str 实现了 Display
        show(10); // 整数实现了 Display
        show(3.14); // 浮点数也实现了 Display

        println!("{}", max(1, 2)); // 2
        println!("{}", max("a", "b")); // b（字符串按字典序比较）
    }
}

// ---------- 6. where 语法 ----------
mod trait_6 {
    use std::fmt::Display;

    // 当 trait 约束变得复杂时，全都写在尖括号里会很难阅读，这时可以用 where 语法
    // where 后面的内容和直接写在泛型参数后面的约束含义完全相同，只是排版更清晰
    fn show<T, U>(a: T, b: U)
    where
        T: Display + PartialOrd,
        U: Display + PartialOrd,
    {
        println!("{a} {b}");
    }

    pub fn func_6() {
        show(10, 20); // 10 20
        show("a", 3.5); // 两个参数的类型可以不同，因为用的是两个泛型 T 和 U
    }
}

fn main() {
    trait_1::func_1();
    trait_2::func_2();
    trait_3::func_3();
    trait_4::func_4();
    trait_5::func_5();
    trait_6::func_6();
}
