// ============================================================================
// 第 33 课：闭包（Closure）
// ============================================================================
// 闭包是一个可以像变量一样保存、传递和调用的匿名函数，
// 并且可以捕获定义它所在作用域中的变量（普通 fn 做不到这一点）。
//
// 语法：|参数1, 参数2| -> 返回类型 { 函数体 }
//       类型通常可以省略，由编译器推断；函数体只有一个表达式时可以省略 {}
//
// 【两个容易混淆的问题】
//   怎么捕获（定义时）：不可变借用 / 可变借用 / 获取所有权
//   怎么调用（trait）  ：Fn / FnMut / FnOnce
//   前者看闭包如何拿到变量，后者看闭包体对变量做了什么。

mod one {
    // ------------------------------------------------------------------------
    // 一、闭包的定义
    // ------------------------------------------------------------------------
    // 闭包的定义
    fn one_1() {
        let _hello = || {
            // 把闭包存进变量；这里只定义、没有调用，所以不会打印
            println!("hello");
        };
        // || 表示闭包没有参数
        // {} 闭包的函数体
    }

    fn one_2() {
        // 定义一个有参数的闭包
        let add = |a: i32, b: i32| -> i32 {
            // 参数和返回值也能像普通函数一样标注类型
            a + b
        };
        let result = add(10, 20);
        println!("{result}")
    }

    pub fn one_main() {
        one_1(); // 调用函数 one_1（它内部只定义了闭包）
        one_2();
    }
}

mod two {
    // ------------------------------------------------------------------------
    // 二、三种捕获方式
    // ------------------------------------------------------------------------
    // 闭包可以使用定义位置附近的变量；编译器默认选择"限制最小"的捕获方式
    fn two_1() {
        // 不可变借用 闭包只读取外部变量 不修改 不获取所有权
        let name = String::from("Rust");
        // 闭包不可变借用 name
        let print_name = || {
            println!("{name}"); // 可以理解为闭包通过不可变引用访问 name
        };
        print_name();
        // 外部依然可以读取name
        println!("{name}");
        // 特点 不会获取所有权 不会修改外部变量 可以同时存在多个不可变借用 闭包结束后 外部变量依然能正常使用
    }

    fn two_2() {
        // 可变借用 如果闭包需要修改外部变量 就需要可变借用
        let mut num = 10; // 这个mut 表示变量可以修改
                          // 闭包可变借用 num
        let mut add = || {
            // 这个mut 表示闭包变量本身允许以可变方式调用
            num += 10;
        };
        add();
        println!("{num}")
        // 特点 不会获取外部变量所有权 可以修改外部变量 同一时间不能有冲突的借用 闭包变量通常要声明为 mut
    }

    fn two_3() {
        // 获取所有权
        let name = String::from("Rust");
        let print_name = move || {
            println!("{name}");
        };
        print_name();
        // println!("{name}"); // 编译错误
        // move 让闭包获取了 name 的所有权，外部的 name 不能再拥有这个 String
        // 这里的 move 并不是把闭包里面的所有变量都变成可变变量，而是改变闭包捕获变量时的所有权方式

        // 如果里面是实现了 Copy 的类型 可以继续使用 move 捕获时 实际上是复制了一份 而不是让外部变量失效
        let num = 10;
        let print_num = move || {
            println!("{num}");
        };
        print_num();
        println!("{num}");
    }

    pub fn two_main() {
        // move 最常见的场景：把闭包交给线程，或从函数中返回闭包
        two_1();
        two_2();
        two_3();
    }
}

mod three {
    // ------------------------------------------------------------------------
    // 三、Fn / FnMut / FnOnce
    // ------------------------------------------------------------------------
    // 三种 trait 决定了一个闭包可以通过什么方式被调用，以及可以调用多少次
    /// Fn 不可变调用  闭包通过不可变引用访问捕获的变量 不修改捕获状态
    /// FnMut 可变调用 闭包需要可变访问捕获的变量 可以修改内部状态
    /// FnOnce 消耗式调用 闭包可能在调用时消耗捕获的变量 因此只能保证调用一次
    // 它们之间有继承关系：Fn 是 FnMut 的子 trait，FnMut 是 FnOnce 的子 trait
    /// 实现了 Fn 的闭包，也实现了 FnMut 和 FnOnce。
    /// 实现了 FnMut 的闭包，也实现了 FnOnce。
    /// 实现了 FnOnce 的闭包，不一定实现 FnMut 或 Fn。

    // 写接收闭包的函数时，按"够用就好"选约束：FnOnce 能接收的闭包最多，Fn 最少
    fn three_1() {
        // Fn 不可变调用
        let num = 10;
        // 闭包只读取 num 没有修改它，也没有把它的所有权移出去
        let print_num = || {
            println!("{num} ");
        };
        // Fn : 调用闭包时，只需要不可变地借用闭包本身

        print_num();
        print_num();
        print_num();
    }

    fn three_2() {
        // FnMut 可变调用
        let mut num = 10;
        // 修改外部变量
        let mut add = || {
            // FnMut 调用时需要可变借用闭包本身
            num += 1;
            println!("{num}");
        };
        // 这个闭包可以重复调用，但是每次调用都会改变内部捕获状态 所以它实现了 FnMut
        add();
        add();
        add();
    }

    fn three_3() {
        //  FnOnce 消耗式调用 它允许闭包在调用时消耗捕获的变量
        let name = String::from("Rust");
        let print_name = move || {
            let value = name; // 把 name 移出去（即使不写 move，这行也会让闭包拿走 name）
            println!("{value}");
        };
        print_name();
        // 编译错误：print_name 在第一次调用时已经被消耗
    }

    fn three_4() {
        // move 决定"怎么捕获"，Fn / FnMut / FnOnce 决定"怎么调用"，两者互相独立
        // move 与 Fn不冲突
        let num = 10;
        let f = move || {
            println!("{num}");
        };
        f();
        f();
        f();
        // 这个闭包依然实现了 Fn 是因为 i32 实现了 Copy  move只是让闭包取得捕获变量的值并不代表每次调用都要消耗这个值

        let name = String::from("Rust");
        let v = move || {
            println!("{name}");
        };
        v();
        v();
        v();
        // println! 只是借用name来格式化输出 没有移动它的所有权 所以这个闭包也实现了Fn
    }

    pub fn three_main() {
        three_1();
        three_2();
        three_3();
        three_4();
    }
}

mod four {
    // ------------------------------------------------------------------------
    // 四、闭包作为返回值
    // ------------------------------------------------------------------------
    // 闭包作为函数返回值
    // 不同闭包拥有不同的匿名类型，因此不能直接使用普通的 fn 返回类型来描述任意闭包

    fn four_1() -> impl Fn(i32) -> i32 {
        // impl Fn(i32) -> i32：返回某个实现了该 trait 的具体类型
        // 返回一个 Fn闭包
        let num = 10;
        move |x| {
            // 这里使用move是因为num是函数内的变量 函数结束后 局部变量会被销毁
            // 如果闭包只借用 num，返回的闭包就可能引用已经失效的数据
            x + num
        }
    }

    fn four_2() -> impl FnMut() -> i32 {
        // 这个函数实现了 FnMut() -> i32 的闭包
        // 返回一个 FnMut闭包
        let mut count = 0;
        move || {
            count += 1;
            count
        }
    }

    fn four_3() -> impl FnOnce() {
        // 返回一个 FnOnce闭包
        let name = String::from("Rust");
        move || {
            let value = name; // 在闭包调用时会讲 name 的所有权移动出去 所以闭包只能保证执行一次
            println!("{value}");
        }
    }

    // 限制：一个函数用 impl Trait 时只能返回同一种具体类型，
    // 如果 if / else 要返回两个不同的闭包，需要用 Box<dyn Fn(i32) -> i32>
    // 这里返回 impl Trait表示 : 返回一个具体类型 但不需要调用者知道这个类型是什么 只需要知道它实现了 Fn()

    pub fn four_main() {
        let add = four_1();
        println!("{}", add(1));
        println!("{}", add(2)); // num 一直保存在闭包里，结果是 12

        let mut counter = four_2();
        println!("{}", counter());
        println!("{}", counter());
        println!("{}", counter()); // 打印 3：count 保存在闭包内部，每次调用都在上次的基础上 +1

        let print = four_3();
        print();
        // print(); // 编译错误
    }
}

fn main() {
    one::one_main();
    two::two_main();
    three::three_main();
    four::four_main();
}
