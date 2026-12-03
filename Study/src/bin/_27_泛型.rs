// 泛型可以理解为 : 编写一个函数 能让它处理多种不同类型的数据类型 而不需要为每种类型写一遍


// 定义一个泛型函数
fn return_value<T>(value:T) -> T { // 这里的 <T> 表示声明了一个泛型参数T
    value
    // <T> : 声明泛型类型参数
    // value:T : 参数的类型是T
    // -> : 返回的类型也是T
    // T并不是关键字 也可以使用其它的来表示
}

// 多个参数
fn get_first<T>(a:T,b:T) -> T {
    a
    // 同一次函数调用中，两个参数的类型必须一致
}

// 多个泛型参数  如果需要让两个参数拥有不同的类型，可以声明多个泛型参数
fn show<A,B>(a:A,b:B) {
    println!("函数调用");
}


// 泛型约束
fn max<T:PartialOrd>(a:T,b:T) ->T { // PartialOrd 它表示类型支持部分比较操作 这叫泛型约束
    if a > b { // 如果不实现PartialOrd 编译会报错 Rust不知道T是否支持 > 等运算
        a
    } else {
        b
    }
}


// 结构体与泛型
struct Data<T,U> { // 表示 Data 是一个泛型结构体
    value:T,
    second:U
}
fn func() {
    let a = Data {value:10,second:3.14};
    let b = Data {value:"Hello",second:10};
    let c = Data {value:3.14,second:"a"};

    println!("{} {} {} {} {} {}",a.value,a.second,b.value,b.second,c.value,c.second);
}


// 枚举与泛型
#[derive(Debug)]
enum Message<T> {
    Data(T),
    None
}

fn func_2() {
    let a = Message::Data(10);
    let b = Message::Data(3.14);
    let c = Message::Data("hello");
    let d:Message<i32> = Message::None; // 使用None需要标注值 因为其本身不包含任何值 编译器无法推断出T是什么
    println!("{:?} {:?} {:?} {:?}",a,b,c,d);

}


// 泛型结构体的impl
struct Info<T> {
    value:T
}
impl<T> Info<T> { // 声明这个 impl 使用的泛型参数
    // 第一个T声明了impl块中泛型参数
    // Info<T>表示这个impl块作用于Info<T>

    fn get_value(&self) -> &T {
        &self.value
    }

    // 泛型方法也可以有自己的泛型参数
    fn convert<U>(self,other:U) -> (T,U) {
        (self.value,other)
    }

    // impl中也一样 只有当泛型实现了PartialOrd 才能使用 一些运算符


}
fn func_3() {
    let a = Info {value:1};
    let b = Info {value:"Hello"};
    println!("{}",a.get_value());
    println!("{}",b.get_value());

    let result = b.convert(10);
    println!("{:?}",result);
}


fn main() {
    let a = return_value(10); // 这个函数既可以接收整数 也可以接收其它类型的数据
    let b = return_value(3.14);
    println!("{a} {b}");


    // 如果有多个参数 那么填入的类型必须一致
    let c = get_first(10,10);
    println!("{c}");
    // let d = get_first("1",10); // 编译不通过

    // 多个泛型参数类型可以不同
    show(10,'1');

    println!("{}",max(10,20));
    println!("{}",max(3.14,3.11));


    func();
    func_2();
    func_3();


}