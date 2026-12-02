// 引用与借用

// 如果不想转移所有权 就借用



fn length(s: &String) -> usize {
    s.len() // 返回字符串长度
}

fn append(s: &mut String) {
    s.push_str("world") // 给字符串末尾追加字符串
}

fn main() {
    let mut s = String::from("hello");
    let n = length(&s); // 不可变借用
    println!("字符串长度:{n}");
    append(&mut s); // 可变借用
    print!("{s}");
}

// 同一时间，要么有任意多个不可变引用，要么只有一个可变引用，不能同时存在
// 引用必须始终有效，不能悬垂
