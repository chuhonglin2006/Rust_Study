// 循环的三种方式

fn main() {
    // loop 无限循环
    let mut count = 0;
    loop {
        count += 1;
        print!("{count} ");
        if count == 5 {
            break;
            // break 可以结束循环。
            // continue 可以跳过当前循环。
        }
    }
    println!();

    // while 循环
    let mut count_2 = 0;
    while count_2 < 5 {
        print!("{count_2} ");
        count_2 += 1;
    }
    println!();

    // for 循环
    for index in 0..5 { // 0..5 表示左闭右开区间 如果希望包含 5 0..=5
        print!("{index} ");
    }
}