// ============================================================
// 第 27 课：泛型（Generics）
// ============================================================
// 泛型可以理解为：编写一个函数，让它能处理"多种不同类型"的数据，
// 而不需要为每种类型都重复写一遍。
// 泛型没有运行时开销：编译时编译器会为用到的每种具体类型各生成一份代码（单态化）。

// ---------- 1. 定义一个泛型函数 ----------
fn return_value<T>(value: T) -> T {
    // <T>       : 声明一个泛型类型参数 T（相当于一个"类型占位符"）
    // value: T  : 参数的类型是 T
    // -> T      : 返回值的类型也是 T
    // T 并不是关键字，只是习惯用法（Type 的首字母），也可以用其它名字
    value
}

// ---------- 2. 多个参数共用同一个泛型 ----------
fn get_first<T>(a: T, _b: T) -> T {
    // 同一次函数调用中，两个参数的类型必须一致（都是 T）
    // 参数名前加下划线（_b）表示"我故意不使用它"，可以避免编译器的"未使用变量"警告
    a
}

// ---------- 3. 多个泛型参数 ----------
// 如果需要让两个参数拥有不同的类型，可以声明多个泛型参数
fn show<A, B>(_a: A, _b: B) {
    println!("函数调用");
}

// ---------- 4. 泛型约束 ----------
// <T: PartialOrd> 表示：T 必须是"支持比较大小"的类型（实现了 PartialOrd 这个 trait），这叫泛型约束
fn max<T: PartialOrd>(a: T, b: T) -> T {
    // 如果没有约束 PartialOrd，编译会报错：
    // 因为 Rust 不知道 T 是否支持 > 这样的运算（比如 T 可能是个不能比较的结构体）
    if a > b {
        a
    } else {
        b
    }
}

// ---------- 5. 结构体与泛型 ----------
struct Data<T, U> {
    // 表示 Data 是一个泛型结构体，两个字段可以是不同的类型
    value: T,
    second: U,
}
fn func() {
    let a = Data {
        value: 10,
        second: 3.14,
    }; // T=i32, U=f64
    let b = Data {
        value: "Hello",
        second: 10,
    }; // T=&str, U=i32
    let c = Data {
        value: 3.14,
        second: "a",
    }; // T=f64, U=&str

    println!(
        "{} {} {} {} {} {}",
        a.value, a.second, b.value, b.second, c.value, c.second
    );
}

// ---------- 6. 枚举与泛型 ----------
// 标准库的 Option<T>、Result<T, E> 就是泛型枚举
#[derive(Debug)]
enum Message<T> {
    Data(T), // 携带一个 T 类型的值
    None,    // 不携带数据
}

fn func_2() {
    let a = Message::Data(10);
    let b = Message::Data(3.14);
    let c = Message::Data("hello");
    // None 本身不包含任何值，编译器无法推断出 T 是什么，所以要手动写 Message<i32>
    let d: Message<i32> = Message::None;
    println!("{:?} {:?} {:?} {:?}", a, b, c, d);
}

// ---------- 7. 泛型结构体的 impl ----------
struct Info<T> {
    value: T,
}
// impl<T> Info<T>：
//   第一个 <T> 是在声明 impl 块里要用的泛型参数
//   Info<T> 表示这个 impl 块是为泛型结构体 Info<T> 实现方法
impl<T> Info<T> {
    // 返回内部值的引用
    fn get_value(&self) -> &T {
        &self.value
    }

    // 泛型方法也可以有自己的泛型参数 U（与结构体的 T 独立）
    // 这里 self 按值传入，所以调用后原来的 Info 就被消耗了
    fn convert<U>(self, other: U) -> (T, U) {
        (self.value, other)
    }

    // 和普通泛型函数一样，如果方法内部想用 > 等运算符，
    // 需要写成 impl<T: PartialOrd> Info<T>，只有 T 实现了 PartialOrd 才能用
}
fn func_3() {
    let a = Info { value: 1 };
    let b = Info { value: "Hello" };
    println!("{}", a.get_value()); // 1
    println!("{}", b.get_value()); // Hello

    let result = b.convert(10);
    println!("{:?}", result); // ("Hello", 10)
}

fn main() {
    // 同一个函数既可以接收整数，也可以接收其它类型的数据
    let a = return_value(10); // T 被推断为 i32
    let b = return_value(3.14); // T 被推断为 f64
    println!("{a} {b}");

    // 如果有多个参数共用同一个泛型，那么传入的类型必须一致
    let c = get_first(10, 10);
    println!("{c}");
    // let d = get_first("1", 10); // 编译不通过：一个是 &str，一个是整数，T 无法同时是两种类型

    // 多个泛型参数，类型可以不同
    show(10, '1');

    println!("{}", max(10, 20)); // 20
    println!("{}", max(3.14, 3.11)); // 3.14

    func();
    func_2();
    func_3();
}
