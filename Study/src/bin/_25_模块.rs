// ============================================================
// 第 25 课：模块（mod）
// ============================================================
// 模块用来把代码分组、划分命名空间，并控制"哪些东西对外可见"。

// ---------- 1. 定义一个模块 ----------
mod student {
    pub fn say_hello() {
        println!("Hello")
    }
    // 模块中可以包含：函数、结构体、枚举、常量、静态变量、其它模块等
    // 在 Rust 中，模块里的内容【默认是私有的】，想让外面访问，需要加 pub 关键字
    // 结构体加了 pub，不代表其中所有字段都公开，每个字段也需要单独加 pub
}

// ---------- 两种特殊的 pub ----------
mod databases {
    pub(crate) fn connect() {
        println!("连接MySQL");
        // pub(crate)：只允许当前 crate（整个项目）内部访问，
        // 如果别的项目把这个库当依赖，是访问不到的
    }
}

mod school {
    mod student {
        // 这里的 student 是 school 的子模块（和最外面的 student 不是同一个），
        // 它本身没有 pub，所以只有 school 内部才能用
        pub(super) fn study() {
            println!("学生");
            // pub(super)：只允许当前模块的"直接父模块"（这里是 school）及其内部访问
        }
    }
    pub fn run() {
        student::study(); // school 是 student 的父模块，所以能访问到 study
    }
}

// ---------- self / super / crate 三种路径 ----------

// 1. self：当前模块
pub mod a {
    pub fn say() {
        println!("Hello");
    }
    pub fn run() {
        self::say(); // self 表示当前模块 a（可以省略不写，直接 say()）
    }
}

// 2. super：父级模块
mod b {
    pub fn say() {
        println!("Rust");
    }
    pub mod c {
        pub fn run() {
            super::say(); // super 表示上一级模块 b，调用的是 b::say
        }
    }
}

// 3. crate：当前 crate 的根模块（即这个文件的最顶层）
mod config {
    pub fn get_name() {
        println!("a"); // 【修正】原来是 print!（不换行），改成 println! 让输出更整齐
    }
}
mod app {
    pub fn run() {
        crate::config::get_name(); // 从 crate 根出发，写出完整路径（绝对路径）
    }
}

fn main() {
    // 使用模块中定义的函数：模块名::函数名()
    student::say_hello();

    // 使用 pub(crate) 的函数
    databases::connect();
    // 使用 pub(super) 的函数：只能通过 school::run 间接调用
    // 【修正】原注释写的是"使用super中定义的函数"，实际调用的是 school 模块对外公开的 run
    school::run();
    // school::study(); // 编译错误：不能直接使用，study 在私有子模块 student 里

    // ---------- use 导入 ----------
    // 前面访问模块内容时都要写完整路径，路径很长就比较麻烦
    // 使用 use 可以把函数"引入"当前作用域
    use student::say_hello;

    say_hello(); // 用了 use，就可以直接写函数名了
    // 不只有函数能使用 use，结构体、整个模块同样可以导入

    // ---------- as 设置别名 ----------
    // 如果两个模块中存在相同名称，或者名字太长，可以使用 as 起别名
    use school::run as school_run;
    school_run();

    a::run();
    b::c::run();
    app::run();
}
