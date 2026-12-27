// ============================================================================
// 第 29 课：常用标准库 trait 详解
// ============================================================================
// 常用 trait详解
//
// 【本课涉及的 trait 一览】
//   Clone       显式复制一个值（手动调用 .clone()）
//   Copy        赋值/传参时自动按位复制（不转移所有权）
//   PartialEq   判断相等（== 和 !=）
//   PartialOrd  比较大小（< > <= >=），结果可能"无法比较"
//   Ord         完整的排序规则（任意两个值都能比较）
//   Default     创建默认值
//   From / Into 不同类型之间的转换
//
// 【怎么让自己的类型拥有这些能力】
//   方式一：#[derive(...)]  让编译器自动生成（最常用）
//   方式二：impl Trait for 类型  手写，可以自定义规则

mod clone {
    // ------------------------------------------------------------------------
    // 一、Clone
    // ------------------------------------------------------------------------
    // clone : 显式克隆一个值
    // clone表示一个类型可以主动复制出一个新的值

    // 定义简化
    pub trait _Clone {
        fn clone(&self) -> Self;
        // 借用当前对象 不会移动原来的对象 返回当前类型的新对象
        // 参数是 &self（不可变借用），所以调用后原对象依然可用；
        // 返回 Self，也就是和原对象同类型的一个全新的值。
        // （这里的 _Clone 是为了演示自己写的简化版，真正使用的是标准库里的 Clone。）
    }
    pub fn func_1() {
        let s1 = String::from("Rust");
        let s2 = s1.clone(); // 使用clone 克隆一个新的String
        println!("{s1} {s2}");
        // 并不是把 s1 的所有权转移给 s2，而是创建了一个新的 String
        // String 的数据在堆上：clone 会在堆上再分配一块内存，把内容完整复制过去。
        // 所以 s1 和 s2 是两个互相独立的字符串，各自拥有自己的堆内存。
    }
    // 什么时候使用clone:
    // 需要保留原对象，同时创建一个副本
    // 需要把拥有所有权的数据传递给另一个地方
    // 需要复制 String、Vec、自定义结构体等数据
    // 不过 Clone 可能涉及内存分配和数据复制，不要在不必要的地方频繁调用
    // （数据越大，clone 越贵。能用引用 & 解决的，就不要随手 clone。）
}

mod copy {
    // ------------------------------------------------------------------------
    // 二、Copy
    // ------------------------------------------------------------------------
    // copy 表示 一个类型在复制或者传参时 可以自动复制 而不是转移所有权
    // copy的定义非常简单:
    pub trait _Copy: Clone {}
    // 注意：Copy 里面一个方法都没有，它是一个"标记 trait"（marker trait）。
    // 它的作用只是告诉编译器："这个类型可以直接按位复制，赋值时不需要转移所有权。"

    // Copy必须同时实现clone
    // 上面 `: Clone` 的意思是：Clone 是 Copy 的"父 trait"，
    // 想实现 Copy，必须先实现 Clone。
    pub fn func_2() {
        let a = 10;
        let b = a; // 对于 Copy 类型，这里是"复制"，而不是"移动"
        println!("{a} {b}");
        // 这里a还能使用 是因为 i32 实现了copy 实际上是复制了一个整数
        // 如果换成 String：let b = a; 之后 a 就失效了（所有权转移给了 b）。
    }
    // 在Rust中 有的类型实现了copy 有的未实现
    // 实现了copy的类型 : i32 i64 u32 f64 bool char &T
    // 未实现: String Vec<T> Box<T>
    // 补充：&T（不可变引用）是 Copy，但 &mut T（可变引用）不是 Copy。
    // 另外，如果一个类型实现了 Copy，就不能再实现 Drop（它们互相排斥）。
    // 规律：数据完全存放在栈上、复制起来很便宜的类型，才适合 Copy；
    //       拥有堆内存（需要释放）的类型不能 Copy。

    // 自定义结构体实现copy
    #[derive(Clone, Copy)] // 表示让编译器自动为 Point 实现 Clone 和 Copy
                           // 但是结构体中的所有字段都必须实现 Copy 比如其中有一个字段是String 这样就会报错
    struct Point {
        x: i32,
        y: i32,
    }
    pub fn func_2_2() {
        let p1 = Point { x: 10, y: 20 };
        let p2 = p1; // Point 是 Copy 类型：这里复制了一份，p1 不会失效
        println!("{} {}", p1.x, p1.y); // p1 仍然可用
        println!("{} {}", p2.x, p2.y);
        // 如果去掉 #[derive(Clone, Copy)]，上面访问 p1 就会报错：
        // borrow of moved value: `p1`（p1 的所有权已经移动给了 p2）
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
// 一句话总结：
//   Clone：显式的、可能很贵的复制（你主动写 .clone()）
//   Copy ：隐式的、一定很便宜的复制（赋值时自动发生）
//   所有 Copy 类型都是 Clone，但反过来不成立。

mod partialeq {
    // ------------------------------------------------------------------------
    // 三、PartialEq
    // ------------------------------------------------------------------------
    // PartialEq：判断两个值是否相等
    // PartialEq 用来判断两个值是否相等 它定义了几个方法 :
    // 1.eq() : 判断是否相等  2.ne() : 判断是否不等   3.Rhs : 表示被比较的另一个类型 默认与当前类型相同
    // 平时使用的 == !=  实际上就是使用 PartialEq 提供的比较能力
    // Rhs 不是方法，而是 trait 的【泛型参数】，
    //       即 PartialEq<Rhs = Self>，表示"拿什么类型和自己比较"，默认是同类型。
    //       a == b 实际上会被编译器翻译成 a.eq(&b)；a != b 对应 a.ne(&b)。
    //       ne 有默认实现（对 eq 取反），所以通常只需要实现 eq。

    pub fn base_use() {
        // 基本使用
        let a = 10;
        let b = 20;
        println!("{}", a == b); // false
        println!("{}", a != b); // true
    }

    // 自定义结构体实现partialeq

    // #[derive(PartialEq)] // 自动生成比较逻辑 但是只有所有条件都满足 两个结构体才相等
    // derive 的规则：所有字段都相等，两个结构体才相等。
    // 因为下面选择手写 impl，所以这里的 derive 保持注释状态（两者不能同时存在，否则冲突）。
    struct Student {
        _name: String, // 字段名前加 _ 是告诉编译器"这个字段没用到，别警告"
        age: u32,
    }

    // 如果不想使用所有字段 那么可以自定义比较规则、
    impl PartialEq for Student {
        // eq 的两个参数都是引用：&self 是左边的值，other 是右边的值
        // Self 在这里就是 Student
        fn eq(&self, other: &Self) -> bool {
            self.age == other.age // 只要两个年龄相等 那么就相等
        }
        // 同样 ne 函数也能自定义
        // 实际开发中，相等的含义最好符合直觉，否则容易引发 bug。
    }
    pub fn func_3() {
        let s1 = Student {
            _name: String::from("张三"),
            age: 18,
        };
        let s2 = Student {
            _name: String::from("李四"),
            age: 20,
        };
        let s3 = Student {
            _name: String::from("王五"),
            age: 18,
        };
        println!("{}", s1 == s2); // 18 vs 20 → false
        println!("{}", s1 == s3); // 18 vs 18 → true（虽然名字不同，但按我们的规则只比年龄）
    }
}

mod partialord {
    // ------------------------------------------------------------------------
    // 四、PartialOrd
    // ------------------------------------------------------------------------
    use std::cmp::Ordering;

    // PartialOrd 用于比较两个值的大小
    // 它提供的核心方法是 :
    pub trait _PartialOrd<Rhs = Self>: PartialEq<Rhs> {
        fn partial_cmp(&self, other: &Rhs) -> Option<Ordering>;
    }

    // 1. PartialOrd 继承了 PartialEq 2.它返回: Option<Ordering>
    // 也就是说：想要比较大小，首先必须能判断相等（PartialEq 是它的父 trait）。
    // Ordering是一个枚举 其中返回值分别代表
    //    返回值	           含义
    // Ordering::Less	   小于
    // Ordering::Equal	   等于
    // Ordering::Greater   大于
    // None	             无法比较
    // 注意：严格来说 None 不是 Ordering 的成员，而是外层 Option 的"空"，
    //       这里为了对照放在同一张表里。

    // 1.基本使用
    pub fn base_use() {
        let a = 10;
        let b = 20;
        println!("{:?}", a.partial_cmp(&b)); // Some(Less)    10 < 20
        println!("{:?}", b.partial_cmp(&a)); // Some(Greater) 20 > 10
        println!("{:?}", a.partial_cmp(&a)); // Some(Equal)   10 == 10
                                             // partial_cmp() 返回的是Option<Ordering> 所以需要Some对比较结果进行包装
                                             // 更准确的说法：partial_cmp 本身返回的就是 Option<Ordering>，
                                             // 能比较出结果时是 Some(Ordering)，所以打印出来带着 Some(...)；
                                             // 不是我们"需要"去包装它。
                                             // 另外 {:?} 是 Debug 格式输出，用来打印枚举这类没有默认显示格式的值。
    }

    // PartialOrd 的运算符
    // 实现 PartialOrd 之后，可以使用: > < >= = 运算符
    // 笔误提醒：最后一个应为 <=，即 > < >= <= 四个运算符。
    // a < b 等价于 a.partial_cmp(&b) == Some(Ordering::Less)

    // 为什么叫 Partial（部分）
    // 并不是所有的数据都能进行比较
    pub fn func_4() {
        // 比如浮点数中的NaN
        let a = f64::NAN; // NaN = Not a Number，比如 0.0/0.0 的结果
        let b = 10.0;
        println!("{:?}", a.partial_cmp(&b)); // None
                                             // NaN 表示非数字 NaN 与任何值比较大小都无法得到有效结果，甚至 NaN 与自身也不相等
                                             // 这就是 f64 只实现了 PartialOrd 而没有实现 Ord 的原因：
                                             // 存在"无法比较"的情况，就不是"完整"的排序。
    }
}

mod ord {
    // ------------------------------------------------------------------------
    // 五、Ord
    // ------------------------------------------------------------------------
    use std::cmp::Ordering;
    // Ord 表示一个类型具有完整的排序规则
    // 核心定义:

    pub trait _Ord: Eq + PartialOrd<Self> {
        fn cmp(&self, other: &Self) -> Ordering;
    }
    // 它继承了 Eq PartialOrd 返回  Ordering   Ord 要求任何两个同类型的值都可以比较大小
    // 对比 partial_cmp：cmp 返回的是 Ordering（没有 Option），
    // 因为 Ord 保证"一定能比较出结果"，不会出现 None。
    // Eq 是 PartialEq 的"加强版"：要求相等关系是完整的（a == a 一定成立）。
    // f64 因为有 NaN，只能是 PartialEq / PartialOrd，不能是 Eq / Ord；
    // 整数、char、String 等都是 Eq + Ord。
    // 排序（sort）、BTreeMap 的键等场景，需要的就是 Ord。

    pub fn func_5() {
        // 基本使用
        let a = 10;
        let b = 20;
        println!("{:?}", a.cmp(&b)); // Ord提供的比较方法，输出 Less
    }

    // 自定义结构体排序
    #[derive(PartialEq, Eq, PartialOrd, Ord)]
    // 四个 trait 要一起派生：因为 Ord 依赖 Eq 和 PartialOrd，PartialOrd 又依赖 PartialEq
    struct Student {
        age: u32,
        score: u32,
    }
    pub fn func_5_5() {
        let s1 = Student { age: 18, score: 90 };
        let s2 = Student { age: 20, score: 80 };
        println!("{}", s1 < s2); // true：先比 age，18 < 20，直接得出结果
                                 // 当使用 derive 自动实现 Ord 时，结构体默认按照字段声明顺序进行字典序比较
                                 // 先比较 age  如果 age 相同，再比较 score
                                 // 也可以使用impl 重写 自定义比较规则
                                 // 所以字段的声明顺序很重要：调换 age 和 score 的位置，比较结果就可能不同。
    }
}

mod default {
    // ------------------------------------------------------------------------
    // 六、Default
    // ------------------------------------------------------------------------
    // Default 表示一个类型可以创建默认值

    pub fn func_6() {
        // 使用default
        let a: i32 = Default::default(); // 0
        let b: String = Default::default(); // ""（空字符串）
        let c: bool = Default::default(); // false
                                          // Default::default() 本身不知道要创建什么类型，
                                          // 编译器靠左边的类型标注（: i32 等）来推断。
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
    // （补充：char 的默认值是 '\0'，即空字符）

    // 使用default创建结构体
    // #[derive(Default)]
    // 如果取消注释，编译器会让每个字段都用自己类型的默认值：
    // name = ""、age = 0、score = 0.0。
    // 前提：所有字段的类型都必须实现了 Default。
    // 下面选择手写 impl，所以 derive 保持注释（两者同时存在会冲突）。
    struct Student {
        name: String,
        age: u32,
        score: f64,
    }
    // 自定义default 有时候我们不希望使用 Rust 自动生成的默认值
    // 例如，我们希望学生默认年龄为 18 岁
    impl Default for Student {
        fn default() -> Self {
            // 返回一个 Self（也就是 Student），不需要参数
            Self {
                name: String::from("未命名"),
                age: 18,
                score: 0.0,
            }
        }
    }
    pub fn func_6_6() {
        let s = Student::default(); // 调用上面自定义的 default
        println!("姓名：{}", s.name); // 未命名
        println!("年龄：{}", s.age); // 18
        println!("分数：{}", s.score); // 0

        // 结构体更新语法与default
        let ss = Student {
            name: String::from("张三"),
            ..Default::default()
        };
        // ..Default::default() 表示 没用手动指定的字段 全部使用默认值
        // `..` 是"结构体更新语法"：.. 后面跟一个同类型的值，
        // 没有显式写出的字段，从这个值里取。这里取的就是上面自定义的默认值，
        // 所以 age = 18，score = 0.0。
        // 写法 ..Default::default() 必须放在字段列表的最后。
        println!("姓名：{}", ss.name); // 张三
        println!("年龄：{}", ss.age); // 18
        println!("分数：{}", ss.score); // 0
    }
}

mod form_and_into {
    // ------------------------------------------------------------------------
    // 七、From 与 Into
    // ------------------------------------------------------------------------
    // from与into长用于不同类型之间的转换
    // 只是模块名，不影响运行；改名时记得同步改 main 里的调用。

    // 1.from : 表示某个类型可以从另一个类型转换而来
    pub fn from() {
        let a: String = String::from("Rust");
        // 使用String的from实现 将字符串字面量转换为String
        // 即：&str → String（相当于 impl From<&str> for String）
        println!("{a}");

        let a: i32 = 100; // 这里用同名变量重新声明（变量遮蔽 shadowing），原来的 a 被覆盖
        let b: i64 = i64::from(a);
        // i32 → i64：从小范围转到大范围，不会丢失数据，所以标准库提供了 From。
        // 反过来 i64 → i32 可能溢出，所以没有 From，需要用 TryFrom（会返回 Result）。
        println!("{b}");
    }

    // 2.into : into与from相反 表示把某个类型转换为目标类型
    pub fn into() {
        let a: i32 = 100;
        let b: i64 = a.into(); // 表示把a转换为目标类型 如果没有明确的目标类型，可能就会出现类型推断错误
                               // 这里目标类型由左边的 `b:i64` 告诉编译器。
                               // 没有类型标注时，一个源类型可能能转成多种类型，编译器就无法决定。
        println!("{b}");
    }

    // from与into的关系 : 只要你为目标类型实现了 From，Rust 就会自动为源类型提供对应的 Into 实现
    // 即：impl From<A> for B  →  自动得到  A.into() → B
    // 标准库里有一个通用实现：impl<T, U: From<T>> Into<U> for T，这就是"自动提供"的来源。
    struct Student {
        age: u32,
    }
    impl From<u32> for Student {
        // 表示：Student 可以从 u32 转换而来
        fn from(age: u32) -> Self {
            Self {
                age, // 字段名和变量名相同，可以简写（字段初始化简写）
            }
        }
    }
    pub fn func_7() {
        let s1 = Student::from(18); // 使用from：写法更直观，明确指出了目标类型
        let s2: Student = 20u32.into();
        // 使用into：20u32 是 u32 类型，目标类型由 `s2:Student` 指定，
        // 所以会调用上面实现的 from。
        println!("{}", s1.age);
        println!("{}", s2.age);
    }
    // 一般来说，推荐优先实现 From，而不是直接实现 Into 因为标准库会自动提供相应的 Into 实现
    // 例外：函数参数写成 `impl Into<String>` 这类泛型约束时，会用到 Into，
    // 这样调用者既可以传 &str，也可以传 String。
}

// ----------------------------------------------------------------------------
// 1. Clone：显式复制，可能很贵；Copy：隐式复制，必须很便宜，且要求同时有 Clone。
// 2. PartialEq 提供 == !=；PartialOrd 提供 < > <= >=，返回 Option<Ordering>。
// 3. Ord 是完整排序（要求 Eq + PartialOrd），f64 因为 NaN 只有 PartialOrd。
// 4. derive 出来的比较，是按字段声明顺序逐个比较；想改规则就手写 impl。
// 5. Default 用来创建默认值，配合 ..Default::default() 可以只写想改的字段。
// 6. From 是"从别的类型转换而来"；实现了 From 就自动获得 Into。转换可能失败时用 TryFrom。
// ----------------------------------------------------------------------------

fn main() {
    clone::func_1(); // 演示：clone 克隆 String
    copy::func_2(); // 演示：i32 的自动复制
    copy::func_2_2(); // 演示：自定义 Copy 结构体
    partialeq::base_use(); // 演示：== 与 !=
    partialeq::func_3(); // 演示：自定义相等规则（只比年龄）
    partialord::base_use(); // 演示：partial_cmp 的三种结果
    partialord::func_4(); // 演示：NaN 无法比较
    ord::func_5(); // 演示：cmp
    ord::func_5_5(); // 演示：derive Ord 的字典序比较
    default::func_6(); // 演示：基本类型的默认值
    default::func_6_6(); // 演示：自定义 Default 与结构体更新语法
    form_and_into::from(); // 演示：From
    form_and_into::into(); // 演示：Into
    form_and_into::func_7(); // 演示：自定义 From 并使用 into
}
