// 所有权


// 每个值都有一个所有者
// 同一时间只能有一个所有者
// 所有者离开作用域，值被自动释放


fn main() {
    let s1 = String::from("hello");
    let s2 = s1; // 所有权移交给s2 s1失效
    // println!("{s1}"); // 编译失败
    println!("{s2}");

    let s3 = s2.clone(); // 深拷贝 两个都可以使用
    println!("{s3},{s2}");


    let s = String::from("hi");
    take(s);
    // s接下来就失效了
    // println!("{s}"); // 编译失败

}


// 函数传参同样会转移所有权
fn take(s:String) {
    println!("{s}");
} // s在这里被释放