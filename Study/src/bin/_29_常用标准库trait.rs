// 常用 trait详解


mod clone {
    // clone : 显式克隆一个值
    // clone表示一个类型可以主动复制出一个新的值

    // 定义简化
    pub trait _Clone {
        fn clone(&self) -> Self;
        // 借用当前对象 不会移动原来的对象 返回当前类型的新对象
    }
    pub fn func_1() {
        let s1 = String::from("Rust");
        let s2 = s1.clone(); // 使用clone 克隆一个新的String
        println!("{s1} {s2}");
        // 并不是把 s1 的所有权转移给 s2，而是创建了一个新的 String
    }
    // 什么时候使用clone:
    // 需要保留原对象，同时创建一个副本
    // 需要把拥有所有权的数据传递给另一个地方
    // 需要复制 String、Vec、自定义结构体等数据
    // 不过 Clone 可能涉及内存分配和数据复制，不要在不必要的地方频繁调用
}

mod copy {
    // copy 表示 一个类型在复制或者传参时 可以自动复制 而不是转移所有权
    // copy的定义非常简单:
    pub trait _Copy: Clone {}

    // Copy必须同时实现clone
    pub fn func_2() {
        let a = 10;
        let b = a;
        println!("{a} {b}");
        // 这里a还能使用 是因为 i32 实现了copy 实际上是复制了一个整数
    }
    // 在Rust中 有的类型实现了copy 有的未实现
    // 实现了copy的类型 : i32 i64 u32 f64 bool char &T
    // 未实现: String Vec<T> Box<T>

    // 自定义结构体实现copy
    #[derive(Clone, Copy)] // 表示让编译器自动为 Point 实现 Clone 和 Copy
    // 但是结构体中的所有字段都必须实现 Copy 比如其中有一个字段是String 这样就会报错
    struct Point {
        x:i32,
        y:i32
    }
    pub fn func_2_2() {
        let p1 = Point {x:10,y:20};
        let p2 = p1;
        println!("{} {}",p1.x,p1.y);
        println!("{} {}",p2.x,p2.y);
    }
}

// Clone与Copy的区别
/*
    对比	            Clone	             Copy
是否需要手动调用	   通常需要	             不需要
是否自动复制	          否 	              是
是否可能分配堆内存	      是	         不会进行堆内存分配
是否需要实现Clone   自身就是 Clone	       必须实现 Clone
典型类型	           String、Vec	       i32、bool、char
*/

mod partialeq {
    // PartialEq：判断两个值是否相等
    // PartialEq 用来判断两个值是否相等 它定义了几个方法 :
    // 1.eq() : 判断是否相等  2.ne() : 判断是否不等   3.Rhs : 表示被比较的另一个类型 默认与当前类型相同
    // 平时使用的 == !=  实际上就是使用 PartialEq 提供的比较能力

    pub fn base_use() {
        // 基本使用
        let a = 10;
        let b = 20;
        println!("{}",a==b);
        println!("{}",a!=b);
    }

    // 自定义结构体实现partialeq

    // #[derive(PartialEq)] // 自动生成比较逻辑 但是只有所有条件都满足 两个结构体才相等
    struct Student {
        _name:String,
        age:u32
    }

    // 如果不想使用所有字段 那么可以自定义比较规则、
    impl PartialEq for Student {
        fn eq(&self, other: &Self) -> bool {
            self.age == other.age // 只要两个年龄相等 那么就相等
        }
        // 同样 ne 函数也能自定义
    }
    pub fn func_3() {
        let s1 = Student { _name: String::from("张三"), age: 18 };
        let s2 = Student { _name: String::from("李四"), age: 20 };
        let s3 = Student { _name: String::from("王五"), age: 18 };
        println!("{}", s1 == s2);
        println!("{}", s1 == s3);
    }
}

mod partialord {
    use std::cmp::Ordering;

    // PartialOrd 用于比较两个值的大小
    // 它提供的核心方法是 :
    pub trait _PartialOrd<Rhs = Self>: PartialEq<Rhs> {
        fn partial_cmp(&self, other: &Rhs) -> Option<Ordering>;
    }

    // 1. PartialOrd 继承了 PartialEq 2.它返回: Option<Ordering>
    // Ordering是一个枚举 其中返回值分别代表
    //    返回值	           含义
    // Ordering::Less	   小于
    // Ordering::Equal	   等于
    // Ordering::Greater   大于
    // None	             无法比较

    // 1.基本使用
    pub fn base_use() {
        let a = 10;
        let b = 20;
        println!("{:?}", a.partial_cmp(&b));
        println!("{:?}", b.partial_cmp(&a));
        println!("{:?}", a.partial_cmp(&a));
        // partial_cmp() 返回的是Option<Ordering> 所以需要Some对比较结果进行包装
    }

    // PartialOrd 的运算符
    // 实现 PartialOrd 之后，可以使用: > < >= = 运算符

    // 为什么叫 Partial（部分）
    // 并不是所有的数据都能进行比较
    pub fn func_4() {
        // 比如浮点数中的NaN
        let a = f64::NAN;
        let b = 10.0;
        println!("{:?}",a.partial_cmp(&b));
        // NaN 表示非数字 NaN 与任何值比较大小都无法得到有效结果，甚至 NaN 与自身也不相等
    }
}

mod ord {
    use std::cmp::Ordering;
    // Ord 表示一个类型具有完整的排序规则
    // 核心定义:

    pub trait _Ord: Eq + PartialOrd<Self> {
        fn cmp(&self, other: &Self) -> Ordering;
    }
    // 它继承了 Eq PartialOrd 返回  Ordering   Ord 要求任何两个同类型的值都可以比较大小

    pub fn func_5() {
        // 基本使用
        let a = 10;
        let b = 20;
        println!("{:?}",a.cmp(&b)); // Ord提供的比较方法
    }

    // 自定义结构体排序
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    struct Student {
        age:u32,
        score:u32
    }
    pub fn func_5_5() {
        let s1 = Student {age:18,score:90};
        let s2 = Student {age:20,score:80};
        println!("{}",s1 < s2);
        // 当使用 derive 自动实现 Ord 时，结构体默认按照字段声明顺序进行字典序比较
        // 先比较 age  如果 age 相同，再比较 score
        // 也可以使用impl 重写 自定义比较规则
    }
}

mod default {
    // Default 表示一个类型可以创建默认值

    pub fn func_6() {
        // 使用default
        let a: i32 = Default::default();
        let b: String = Default::default();
        let c: bool = Default::default();
        println!("{a} {b} {c}");
    }
    // 常见类型的默认值
    // i32	0
    // u32	0
    // f64	0.0
    // bool	false
    // String	空字符串
    // Vec<T>	空 Vec
    // Option<T>	None

    // 使用default创建结构体
    // #[derive(Default)]
    struct Student {
        name:String,
        age:u32,
        score:f64
    }
    // 自定义default 有时候我们不希望使用 Rust 自动生成的默认值
    // 例如，我们希望学生默认年龄为 18 岁
    impl Default for Student {
        fn default() -> Self {
            Self {
                name:String::from("未命名"),
                age:18,
                score:0.0
            }
        }
    }
    pub fn func_6_6() {
        let s = Student::default();
        println!("姓名：{}", s.name);
        println!("年龄：{}", s.age);
        println!("分数：{}", s.score);


        // 结构体更新语法与default
        let ss = Student {
            name:String::from("张三"),
            ..Default::default()
        };
        // ..Default::default() 表示 没用手动指定的字段 全部使用默认值
        println!("姓名：{}", ss.name);
        println!("年龄：{}", ss.age);
        println!("分数：{}", ss.score);
    }
}

mod form_and_into {
    // from与into长用于不同类型之间的转换

    // 1.from : 表示某个类型可以从另一个类型转换而来
    pub fn from() {
        let a:String = String::from("Rust");
        // 使用String的from实现 将字符串字面量转换为String
        println!("{a}");

        let a:i32 = 100;
        let b:i64 = i64::from(a);
        println!("{b}");
    }

    // 2.into : into与from相反 表示把某个类型转换为目标类型
    pub fn into() {
        let a:i32 = 100;
        let b:i64 = a.into(); // 表示把a转换为目标类型 如果没有明确的目标类型，可能就会出现类型推断错误
        println!("{b}");
    }

    // from与into的关系 : 只要你为目标类型实现了 From，Rust 就会自动为源类型提供对应的 Into 实现
    struct Student {
        age:u32
    }
    impl From<u32> for Student {
        fn from(age: u32) -> Self {
            Self {
                age
            }
        }
    }
    pub fn func_7() {
        let s1 = Student::from(18); // 使用from
        let s2:Student = 20u32.into();
        println!("{}", s1.age);
        println!("{}", s2.age);
    }
    // 一般来说，推荐优先实现 From，而不是直接实现 Into 因为标准库会自动提供相应的 Into 实现
}


fn main() {
    clone::func_1();
    copy::func_2();
    copy::func_2_2();
    partialeq::base_use();
    partialeq::func_3();
    partialord::base_use();
    partialord::func_4();
    ord::func_5();
    ord::func_5_5();
    default::func_6();
    default::func_6_6();
    form_and_into::from();
    form_and_into::into();
    form_and_into::func_7();
}