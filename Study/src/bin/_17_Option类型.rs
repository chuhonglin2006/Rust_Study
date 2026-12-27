// ============================================================
// 第 17 课：Option 类型
// ============================================================
// Rust 没有 null（空值）。如果"一个值可能不存在"，就用 Option<T> 来表示。
// 很多函数的返回值都是 Option<T>，例如：找一个值——找到了返回这个值，没找到就表示"不存在"。
//
// 它的定义是一个枚举：
// enum Option<T> {
//     Some(T), // 有值，值的类型是 T
//     None,    // 没有值
// }
// Option 在"预导入（prelude）"里，Some、None 可以直接使用，不需要 use

// 返回 Option 的函数：除数为 0 时没有结果，所以返回 None
fn func(a: i32, b: i32) -> Option<i32> {
    if b == 0 {
        None
    } else {
        Some(a / b)
    }
}

fn main() {
    // ---------- 创建 Option ----------
    let x = Some(5); // 类型推断为 Option<i32>
    let y = Some("Hello"); // Option<&str>
    let z: Option<i32> = None; // None 里没有值可供推断，必须标注类型
    println!("{:?} {:?} {:?}", x, y, z); // Some(5) Some("Hello") None

    // ---------- 使用返回 Option 的函数 ----------
    println!("{:?}", func(10, 2)); // Some(5)
    println!("{:?}", func(10, 0)); // None

    // ---------- 取出 Option 中的值 ----------
    let r = func(10, 2);

    // 方法 1：match（最完整，必须处理 Some 和 None 两种情况）
    match r {
        Some(n) => {
            println!("结果为:{n}")
        }
        None => {
            println!("除数不能为0")
        }
    };

    // 方法 2：if let（只关心 Some 的情况，写法更简洁）
    if let Some(n) = func(10, 2) {
        println!("结果是:{n}");
    } else {
        println!("没有结果");
    };

    // 方法 3：unwrap 强行取值——是 Some 就取出来，是 None 就直接 panic（程序崩溃）
    let x = Some(5);
    println!("{}", x.unwrap());

    let q: Option<i32> = None;
    // q.unwrap(); // 值为 None 时会 panic
    // q.expect("这里应该有值"); // 同样 panic，但会显示你写的自定义信息，方便排查

    // ---------- 提供默认值（更安全的取值方式）----------
    println!("{}", q.unwrap_or(0)); // 没取到值，就使用你指定的默认值 0
    println!("{}", q.unwrap_or_default()); // 使用该类型的默认值（i32 的默认值是 0）
    println!("{}", q.unwrap_or_else(|| 100)); // 100。用闭包"惰性计算"默认值，默认值计算开销大时用它
                                              // 区别：unwrap_or(…) 不管需不需要都会先算出默认值；unwrap_or_else(…) 只有 None 时才执行闭包

    // ---------- 判断状态 ----------
    let w = Some(1);
    println!("{}", w.is_some()); // true：是否有值
    println!("{}", w.is_none()); // false：是否没有值
    println!("{}", w.is_some_and(|n| n > 3)); // false：有值，并且值大于 3 才为 true

    // ---------- map：对里面的值进行变换 ----------
    let o = Some(5);
    let o = o.map(|n| n * 2); // |n| n * 2 是闭包（匿名函数），把 Some 里的值乘 2
                              // Some 时执行变换，None 时原样保持 None
    println!("{:?}", o); // Some(10)

    // ---------- filter：不满足条件就变成 None ----------
    println!("{:?}", Some(5).filter(|n| n % 2 == 0)); // None（5 不是偶数）
    println!("{:?}", Some(4).filter(|n| n % 2 == 0)); // Some(4)

    // ---------- and_then：链式调用多个可能失败的步骤 ----------
    // map 的闭包返回普通值；and_then 的闭包返回的是另一个 Option，避免出现 Option<Option<T>>
    println!("{:?}", Some(4).and_then(|n| func(100, n))); // Some(25)
    println!("{:?}", Some(0).and_then(|n| func(100, n))); // None（除数为 0）

    // ---------- or / or_else：None 时使用备选 ----------
    let sa: Option<i32> = None;
    println!("{:?}", sa.or(Some(1))); // sa 为 None，所以用备选的 Some(1)
    println!("{:?}", sa.or_else(|| Some(2))); // 备选值用闭包惰性计算：Some(2)

    // ---------- ok_or：把 Option 转成 Result ----------
    // None 变成 Err(给定的错误)，Some(v) 变成 Ok(v)（Result 见第 18 课）
    let ss: Option<i32> = None;
    let sr: Result<i32, &str> = ss.ok_or("None");
    println!("{:?}", sr); // Err("None")

    // ---------- take：取走值，原位置留下 None ----------
    let mut xx = Some(5);
    let yy = xx.take(); // 把 xx 里的值拿出来给 yy，xx 自己变成 None
    println!("{:?} {:?}", xx, yy); // None Some(5)

    // ---------- as_ref / as_mut：不转移所有权地使用 ----------
    // Option<String> 直接调用 map 会把里面的 String "移走"，之后原变量就不能用了
    // as_ref() 会把 Option<String> 变成 Option<&String>（借用），原变量不受影响
    let name: Option<String> = Some(String::from("Rust"));
    let len = name.as_ref().map(|s| s.len());
    println!("{:?} {:?}", name, len); // Some("Rust") Some(4)，name 依然可用
}
