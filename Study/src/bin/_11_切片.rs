// 切片操作


fn main() {
    let s = String::from("hello world");
    let hello = &s[0..5]; // 从0到5 不包含5
    println!("{hello}");
    let world = &s[6..11];
    println!("{world}");

    // 数组的切片
    let arr = [1,2,3,4,5];
    let part = &arr[1..3]; // 下标1到3 不包含3
    println!("{},{}",part[0],part[1]);
}