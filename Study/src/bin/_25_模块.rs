// 1.模块



// 定义一个模块
mod student {
    pub fn say_hello() {
        println!("Hello")
    }
    // 模块中可以包含: 函数 结构体 枚举 常量 静态变量 其它模块等
    // 在Rust中 模块中的数据默认是私有的 要想访问 需要使用 pub 关键字
    // 结构体使用了pub关键字 但是不代表其中所有字段都公开 字段也需要使用pub关键字
}

// 两种pub
mod databases {
    pub(crate) fn connect() {
        println!("连接MySQL");
        // crate 只允许当前crate内部访问 外部依赖这个库的项目不能访问
    }
}

mod school {
    mod student {
        pub(super) fn study() {
            println!("学生")
            // super 只允许当前模块的直接父模块及其内部访问
        }
    }
    pub fn run() {
        student::study();
    }
}

// self super crate三种路径

// 1.self : 当前模块
pub mod a {
    pub fn say() {
        println!("Hello");
    }
    pub fn run() {
        self::say(); // 表示当前模块
    }
}

// 2.super : 父级模块
mod b {
    pub fn say() {
        println!("Rust");
    }
    pub mod c {
        pub fn run() {
            super::say(); // 调用父级模块的函数
        }
    }
}

// 3.crate : 当前 crate 的根模块
mod config {
    pub fn get_name() {
        print!("a");
    }
}
mod app {
    pub fn run() {
        crate::config::get_name(); // 从当前crate的根模块开始寻找
    }
}

fn main() {
    // 使用模块中定义的函数
    student::say_hello();

    // 使用crate中定义的函数
    databases::connect();
    // 使用super中定义的函数
    school::run();
    // school::study(); // 不能使用


    // use导入模块
    // 前面访问模块内容时需要写模块路径 如果路径很长 就比较麻烦
    // 使用use可以导入函数
    use student::say_hello;

    say_hello(); // 使用了use 就可以直接使用函数了
    // 不只有函数能使用use 结构体 整个模块同样能导入


    // as 设置别名 如果两个模块中存在相同名称 可以使用as
    use school::run as school_run;
    school_run();


    a::run();
    b::c::run();
    app::run();

}