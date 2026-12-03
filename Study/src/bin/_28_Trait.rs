// Trait : 定义一组类型应该具备的行为


struct Student {
    name:String
}
struct Teacher {
    name:String
}


// trait的基本使用
mod trait_1 {
    use crate::{Student, Teacher};

    trait Intro1 { // 定义一个trait
        fn intro1(&self) {}  // 这里是个空实现 具体方法在下面重写 但是这里可以放统一的方法
    }

    impl Intro1 for Student {
        // 重写trait的方法
        fn intro1(&self) {
            println!("我是学生:{}",self.name);
        }
    }
    impl Intro1 for Teacher {
        fn intro1(&self) {
            println!("我是老师:{}",self.name);
        }
    }

    pub fn func_1() {
        let stu = Student {name:String::from("小明")};
        let tea = Teacher {name:String::from("小红")};
        stu.intro1();
        tea.intro1();
    }
}

// Trait与泛型 如果希望一个函数能接收不同类型的结构体来输出不同的结果 这时要使用泛型
mod trait_2 {
    use crate::{Student, Teacher};

    trait Intro2 {
        fn intro2(&self) {}
    }
    impl Intro2 for Student {
        fn intro2(&self) {
            println!("我是学生:{}",self.name);
        }
    }
    impl Intro2 for Teacher {
        fn intro2(&self) {
            println!("我是老师:{}",self.name);
        }
    }
    fn intro2_person<T:Intro2>(person:T) { // 接收任意类型 T，但这个类型必须实现 Intro2
        person.intro2();
    }
    pub fn func_2() {
        let stu = Student {name:String::from("小明")};
        let tea = Teacher {name:String::from("小红")};
        intro2_person(stu);
        intro2_person(tea);
    }
}

// 默认方法
mod trait_3 {
    use crate::{Student,Teacher};

    // 如果某个方法对于大多数类型都可以使用相同的实现，就可以直接在 Trait 中编写方法体

    trait Intro3 {
        // 默认方法
        fn intro3 (&self) {
            println!("大家好:{}",self.name()); // 默认方法可以访问 self 但是要添加一个方法 并且重写
        }
        fn name(&self) -> &str;
    }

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
        let a = Student {name:String::from("小明")};
        let b = Teacher {name:String::from("小红")};
        a.intro3();
        b.intro3();
    }
}

// impl Trait 作为函数参数
mod trait_4 {
    use crate::Student;

    trait Intro4 {
        fn intro4(&self) {}
    }

    impl Intro4 for Student {
        fn intro4(&self) {
            println!("我是学生:{}",self.name);
        }
    }

    fn intro4_person(person:impl Intro4) {
        person.intro4();
    }

    pub fn func_4() {
        intro4_person(Student {name:String::from("小明")});
    }
}

// Trait约束
mod trait_5 {
    use std::fmt::Display;

    // 在使用泛型时，限制这个泛型类型必须实现了某个 trait
    // 泛型 T 可以是任何类型，编译器不知道它能做什么，所以你不能随便调用方法
    fn show<T:Display>(value:T) {
        println!("{value}"); // 此时编译器不知道T实现了println方法 所以调用会报错
    } // 只需要加上 Display 就是告诉编译器 T 一定实现了 Display 方法

    // 如果想让一个函数既能做一件事 又能做其他的 可以实现多个Trait
    fn max<T:Display + PartialOrd>(a:T,b:T) ->T {
        if a > b {
            a
        } else {
            b
        }
    }

    pub fn func_5() {
        show("10");
        show(10);
        show(3.14);

        println!("{}",max(1,2));
        println!("{}",max("a","b"));
    }
}

// where语法
mod trait_6 {
    use std::fmt::Display;

    // 当 Trait Bound 变得复杂时，直接写在泛型参数后面可能很难阅读 这时就能使用where语法

    fn show<T,U>(a:T,b:U) where // 表示泛型约束 它和直接写在泛型参数后面的约束 含义相同
        T:Display + PartialOrd,
        U:Display + PartialOrd, {
        println!("{a} {b}");
    }

    pub fn func_6() {
        show(10,20);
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
