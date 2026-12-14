// ============================================================
// 第 3 课：const 与 static
// ============================================================
// Rust 有两种声明"全局值"的方式：
//   const  : 常量
//   static : 静态变量

// ---------- const 常量 ----------
const PI: f64 = 3.14;
const MAX_SIZE: usize = 1024;
const PORT: u16 = 8080;
/*
const 的规则：
1. 必须指定类型（不能省略，不像 let 可以推断）
2. 必须在声明时初始化
3. 不能被修改（也不能加 mut）
4. 名称通常使用"全大写 + 下划线"命名（如 MAX_SIZE）
5. 值必须能在【编译期】确定（不能是运行时才知道的值，比如读文件的结果）
*/

// ---------- static 静态变量 ----------
static MAX: usize = 1024;
/*
static 的特点：
1. 在程序运行期间一直存在
2. 有固定的静态存储位置（固定的内存地址）
3. 可以通过引用获取它的地址
4. 普通 static 是不可变的，不能像普通变量一样直接修改
*/

// ---------- static mut：可变静态变量 ----------
static mut SIZE: usize = 100;
// 可变的全局变量很危险（多线程同时改会数据竞争），所以每次读写都必须放进 unsafe 块

fn main() {
    println!("{PI} {MAX_SIZE} {PORT}");

    // const 也可以定义在函数内部（作用域只在这个函数里）
    const LOCAL_MAX: u32 = 200; // 函数作用域，只能在 main 里用
    println!("{LOCAL_MAX}");

    // 取 static 的地址并打印（{:p} 用于打印指针/引用的地址）
    let a = &MAX;
    println!("{:p}", a);

    // const 与 static 的核心区别：
    // const  是"常量值"，编译器可以直接在每个使用的位置把它的值替换进去，
    //        不保证每次引用都指向同一块内存
    // static 有"唯一的静态存储位置"，同一个静态项的引用始终指向同一块内存

    // 修改 static mut 必须使用 unsafe 块：
    // 因为多线程同时修改可能产生数据竞争，编译器无法替你保证安全，需要你自己负责
    unsafe {
        SIZE += 1;
    }

    // 实际开发中应尽量避免 static mut，需要可修改的全局计数器时，
    // 推荐用原子类型（线程安全，且不需要 unsafe）：
    use std::sync::atomic::{AtomicUsize, Ordering};
    static COUNTER: AtomicUsize = AtomicUsize::new(0);
    COUNTER.fetch_add(1, Ordering::SeqCst); // 原子地加 1
    println!("{}", COUNTER.load(Ordering::SeqCst)); // 读取当前值，输出 1
}
