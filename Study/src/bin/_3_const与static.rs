// Rust有两种全局值声明的方式
// const: 常量
// static: 静态变量


// const常量
const PI: f64 = 3.14;
const MAX_SIZE: usize = 1024;
const PORT: u16 = 8080;
/*
常量必须指定类型
常量必须在声明时初始化
常量不能被修改
常量名称通常使用全大写蛇形命名法
常量值必须能够在编译期确定
*/


// static静态变量
static MAX: usize = 1024;
/*
在程序运行期间一直存在
具有固定的静态存储位置
可以通过引用获取它的地址
不能像普通变量一样直接修改（普通 static 是不可变的）
*/

// static mut: 可变静态变量
static mut SIZE: usize = 100;


fn main() {
    println!("{PI} {MAX_SIZE} {PORT}");
    // LOCAL_MAX 定义在函数作用域 GLOBAL_MAX 定义在模块作用域
    const LOCAL_MAX: u32 = 200;
    println!("{LOCAL_MAX}");
    // const 特点: 编译期确定

    let a = &MAX;
    println!("{:p}",a);

    // const 是常量值，编译器可以直接在使用位置替换它的值，不保证每次引用都指向同一块内存
    // static 有唯一的静态存储位置，同一个静态项的引用指向同一块内存


    unsafe { // 这里需要使用unsafe包裹起来才能改变 防止多线程数据竞争
        SIZE += 1;
    }

}