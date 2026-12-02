// Rust中很多函数的返回值都是 Option<T>
//  找一个值: 找到了返回具体的值  没找到表示不存在


// enum Option<T> {
//     Some(T), // 有值 值为T
//     None // 没有值
// } 它在预导入（prelude）里，Some、None 可以直接使用，不需要 use


// 返回Option的函数
fn func(a: i32,b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}


fn main() {
    // 创建Option
    let x= Some(5); // Option<i32>
    let y = Some("Hello"); // Option<&str>
    let z: Option<i32> = None; // None 必须标注类型
    println!("{:?} {:?} {:?}", x, y, z);

    // 使用返回Option的函数
    println!("{:?}",func(10,2)); // Some(5)
    println!("{:?}",func(10,0)); // None


    // 取出Option中的值
    let r = func(10,2);
    // 1.match 最完整
    match r {
        Some(n) => {
            println!("结果为:{n}")
        }
        None => {
            println!("除数不能为0")
        }
    };

    // 2.if let 只关心Some
    if let Some(n) = func(10,2) {
        println!("结果是:{n}");
    } else {
        print!("没有结果");
    };

    // 3.强行取值 None时 panic
    let x = Some(5);
    println!("{}",x.unwrap());

    let q: Option<i32> = None;
    // q.unwrap(); // 值为None时会 panic
    // q.expect("这里应该有值"); // panic 并带自定义信息

    // 提供默认值
    println!("{}",q.unwrap_or(0)); // 未取到值 使用默认值
    println!("{}",q.unwrap_or_default()); // 默认值 0
    println!("{}",q.unwrap_or_else(|| 100)); // 100 惰性计算 默认值开销大时使用


    // 判断状态
    let w = Some(1);
    println!("{}",w.is_some());
    println!("{}",w.is_none());
    println!("{}",w.is_some_and(|n| n > 3)); // 判断是否有值 且值大于3


    // map 对里面的值进行交换
    let o = Some(5);
    let o = o.map(|n|n * 2); // 将Some中的值 x2
    // Some 时变换，None 时原样保持 None
    println!("{:?}",o);


    // filter 不满足条件变 None
    println!("{:?}",Some(5).filter(|n| n % 2 == 0)); // None
    println!("{:?}",Some(4).filter(|n| n % 2 == 0));


    // or / or_else：None 时用备选
    let sa: Option<i32> = None;
    println!("{:?}",sa.or(Some(1))); // 值为None时 使用有值的

    // ok_or 转为Result
    let ss: Option<i32> = None;
    let sr: Result<i32,&str> = ss.ok_or("None");
    println!("{:?}",sr);

    // take 取走值 原位置留下None
    let mut xx = Some(5);
    let yy = xx.take();
    println!("{:?} {:?}",xx,yy);


    // as_ref as_mut 不转移所有权的使用
    // Option<String> 调用 map 会把里面的 String 移走，之后原变量就不能用了
    let name: Option<String> = Some(String::from("Rust"));
    let len = name.as_ref().map(|s| s.len());
    println!("{:?} {:?}",name,len);
}