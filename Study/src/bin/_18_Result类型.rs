// Result类型用来表示 操作可能成功 也可能失败 失败时带上错误信息


// enum Result<T, E> {
//     Ok(T),   // 成功，携带结果值 T
//     Err(E),  // 失败，携带错误信息 E
// }


// 返回Result
fn func(a:i32,b:i32) -> Result<i32,String> {
    if b == 0 {
        Err(String::from("除数不能为0"))
    } else {
        Ok(a / b)
    }
}


fn main() {
    let result_1 = func(10,2);
    let result_2 = func(10,0);
    println!("{:?}\n{:?}",result_1,result_2);


    // 处理Result

    // 1.match
    match "10".parse::<i32>() { // 字符串解析法 将字符串转换为指定的数据类型
        Ok(n) => println!("解析成功:{n}"),
        Err(e) => println!("解析失败:{e}"),
    }

    // 2.if let
    if let Ok(n) = "10".parse::<i32>() {
        println!("解析成功:{n}")
    } else {
        println!("解析失败")
    }

    // 3.unwrap / expect
    let n = "42".parse::<i32>().unwrap(); // 失败panic
    let m = "42".parse::<i32>().expect("解析失败"); // panic时带自定义信息
    println!("{:?} {:?}",n,m);


    // 提供默认值
    let n_1 = "abc".parse::<i32>().unwrap_or(0);
    let n_2 = "abc".parse::<i32>().unwrap_or_default();
    println!("{:?} {:?}",n_1,n_2);


    // 判断状态
    let r: Result<i32,String> = Ok(5);
    println!("{}",r.is_ok());
    println!("{}",r.is_err());
    println!("{}",r.is_ok_and(|n| n > 10));


    // map 转换值
    let x = "5".parse::<i32>().map(|n| n * 2);
    println!("{:?}",x);
    let xx = "s".parse::<i32>().map(|n| n * 2); // 错误原样保留
    println!("{:?}",xx);


    // ok转为Option
    let a: Option<i32> = "42".parse::<i32>().ok(); // Some(42)
    let b: Option<i32> = "abc".parse::<i32>().ok(); // None 丢弃错误信息
    println!("{:?} {:?}",a,b);

    // or or_else 尝试备选方案
    let p: Result<i32,String> = "abc".parse::<i32>().or(Ok(20));
    let pp = "abc".parse::<i32>().or_else(|_| "10".parse::<i32>());
    println!("{:?} {:?}",p,pp);


    // as_ref 借用而不转移所有权
    let v: Result<String,String> = Ok(String::from("hi"));
    let len = v.as_ref().map(|s| s.len());
    println!("{:?} {:?}",v,len);





}