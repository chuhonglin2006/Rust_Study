// Rust 是一门静态类型语言 每个变量都有明确的类型
// 有符号整数：可以表示负数、零、正数
// 无符号整数：只能表示零和正数




/*
i8	8 位有符号整数	-10
i16	16 位有符号整数	100
i32	32 位有符号整数	1000
i64	64 位有符号整数	10000
u8	8 位无符号整数	255
u32	32 位无符号整数	100
u64	64 位无符号整数	1000
usize	与平台相关的无符号整数	数组索引
f32	32 位浮点数	3.14
f64	64 位浮点数	3.1415926
bool	布尔值	true
char	Unicode 字符	'A'
*/


fn main() {
    // 有符号整数
    let a: i8 = -100;
    let b: i16 = 30000;
    let c: i32 = 10000000;
    let d: i64 = 10000000000000000;
    let e: i128 = 10000000000000000000000000000000000;
    println!("{a} {b} {c} {d} {e}");
    // i后面的数字表示bit 8bit = 1字节

    // 无符号整数
    let ua: u8 = 255;
    let ub: u16 = 65535; // 端口号范围为 0-65535 u16非常适合
    let uc: u32 = 100000;
    let ud: u64 = 1000000000;
    let ue: u128 = 1000000000000;
    println!("{ua} {ub} {uc} {ud} {ue}");

    // isize与usize 它们的位数取决于当前平台的架构
    // 32位平台两个都是32位 64位平台两个都是64位
    let ia: isize = -100; // 平台相关的有符号整数
    let ub: usize = 100; // 平台相关的无符号整数
    println!("{ia} {ub}");
    // 涉及数组下标、切片索引、容器长度、内存大小时，通常使用 usize

    // as类型转换 可以使用as进行显式类型转换
    let f_1: i32 = 100;
    let f_2: i64 = f_1 as i64;
    println!("{f_2}");

    let g_1: i32 = 100;
    let g_2: i8 = g_1 as i8; // 因为100在i8的范围内 所以转换没问题
    println!("{g_2}");

    let h_1: i32 = 300;
    let h_2: i8 = h_1 as i8; //对于整数到较小整数类型的转换保留目标类型对应的低位比特并按照目标类型解释结果
    println!("{h_2}"); // 300的二进制 : 00000001 00101100  i8只能保存后8位换为10进制就是44

    // 有符号与无符号整数之间的转换
    let q: i32 = -10;
    let uq: u32 = q as u32;
    println!("{uq}");// 因为 as 转换不会检查这个负数是否适合 u32，而是按照目标类型的位模式进行转换
    // as 不会帮你检查整数转换是否安全

    // 浮点数与整数之间的转换
    let fa: f64 = 3.99;
    let ia: i32 = fa as i32;
    println!("{ia}"); // 这里不是四舍五入 而是之间截断小数部分

    let aa: i32 = 100;
    let fbb = aa as f64;
    println!("{fbb}"); // 整数转换为浮点数
    // 如果整数非常大，转换成浮点数可能会丢失精度

    // as 和 TryFrom 的区别 如果需要进行比较安全的整数类型转换，可以使用 TryFrom

    let r: i32 = 300;
    let ur= i8::try_from(r);
    println!("{:?}",ur);// 这里返回的是Result类型  Ok(value)：转换成功 Err(error)：转换失败


    // 整数溢出 : 一个整数运算结果超出了当前类型能表示的范围
    // let p: u8 = 255;
    // let pp = p + 1; // 255再加1就超过了最大值
    // println!("{pp}"); // 在debug模式下会报错
    // 在Release模式下 它会按照整数类型的位宽进行回绕

    // checked_add: 检查溢出
    let ppp: u8 = 255;
    let pppp = ppp.checked_add(1);
    println!("{:?}",pppp); // 如果溢出 返回 None

    // overflowing_add: 返回结果和溢出标志
    let number_1: u8 = 255;
    let (result,overflow) = number_1.overflowing_add(1);
    println!("结果是:{result},是否溢出:{overflow}");

    // saturating_add: 饱和加法 如果超过最大值 就停留在最大值
    let number_2: u8 = 255;
    let number_3 = number_2.saturating_add(1);
    println!("{number_3}");


    // 符合类型

    // 元组 : 长度固定 可以混合类型
    let tup: (i32,f64,char) = (500, 3.14,'A');
    let (x,y,z) = tup; // 解构
    println!("{},{},{}",tup.0,tup.1,tup.2); // 直接按索引访问
    println!("{x},{y},{z}"); // 直接访问

    // 数组 : 长度固定 同类型 存在栈上
    let arr = [1,2,3,4,5];
    let zeros = [0; 10]; // 10个0
    println!("{}",arr[0]); // 按下标访问
    println!("{}",zeros[0]);
}