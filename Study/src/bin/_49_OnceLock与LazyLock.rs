//! OnceLock 只初始化一次 : 解决某份数据只初始化一次的问题
//! LazyLock 第一次访问时初始化一次 : 解决数据只需要使用一次时才初始化的问题



mod one {
    /// OnceLock : 只初始化一次的容器
    /// 一个 OnceLock 实例最多成功初始化一次，初始化后可以被多个线程共享读取
    use std::sync::{OnceLock,Arc};
    use std::thread;

    fn one_1() {
        // 基本使用
        // 创建一个空的OnceLock
        let cell = OnceLock::new();

        // 第一次初始化
        cell.set(100).unwrap();

        // 获取数据
        println!("{}",cell.get().unwrap());

        // 再次尝试初始化
        let result = cell.set(200);
        // set() 尝试设置数据 如果容器未初始化 就会设置成功 如果已初始化就会返回Err并把没有设置进去的值返还给调用者

        println!("第二次初始化:{:?}", result);

        // 数据仍然是 100
        println!("{}", cell.get().unwrap());
    }

    /// 常用方法 :
    /// new() 创建空容器
    /// ser(value) 设置值
    /// get() 获取已初始化的值
    /// get_or_init(|| {}) 如果没有闭包初始化 就执行闭包初始化
    /// get_or_try_init() 尝试初始化并允许返回错误

    fn one_2() {
        // 配合static 全局共享配置

        // 定义一个全局静态变量 (此处存放在函数内 是一个局部静态变量)

        static CONFIG:OnceLock<String> = OnceLock::new();

        fn get_config() -> &'static String {
            // static 变量在整个程序运行期间都存在，所以通过它获取的内部数据引用可以具有 'static 生命周期
            CONFIG.get_or_init(|| {
                println!("正在初始化配置");
                String::from("App Config")
            })
        }
        // 第一次获取
        println!("{}", get_config());

        // 第二次获取
        println!("{}", get_config());
    }

    fn one_3() {
        // 多线程初始化
        let config = Arc::new(OnceLock::new());

        let mut handles = vec![];

        for i in 0..5 {
            let config = Arc::clone(&config);
            let handle = thread::spawn(move || {
                let value = config.get_or_init(|| {
                    println!("线程{i}正在初始化");
                    String::from("共享配置")
                });
                println!("线程{i}获取到:{value}");
            });
            handles.push(handle);
        }
        for handle in handles {
            handle.join().unwrap();
        }
    // 可能只有一个线程真正执行闭包 其它线程会等待初始化完成 然后获取同一个值
    // OnceLock 初始化闭包发生 panic 时，初始化不会成功，容器仍然可以在后续尝试初始化；
    }




    pub fn one_main() {
        one_1();
        one_2();
        one_3();
    }
}

mod two {
    /// LazyLock : 创建时就指定初始化函数 第一次访问数据时自动执行
    use std::sync::{LazyLock};
    use std::thread;

    fn two_1() {
        // 基本使用
        // 创建延迟初始化变量
        let config = LazyLock::new(|| {
            println!("正在初始化");

            String::from("App Config")
            // 这里虽然已经创建了config 但是内部的String不会立即创建

        });
        println!("变量已创建");

        // 第一次访问 执行初始化闭包
        println!("{}",*config); // LazyLock<T>实现了 Deref Trait * 就是通过解引用获取内部的值

        // 第二次访问 直接使用之前的数据
        println!("{}",*config);


    }

    fn two_2() {
        // 多线程初始化

        static CONFIG: LazyLock<String> = LazyLock::new(|| {
            println!("正在加载配置");
            String::from("mysql://localhost:3306/xxx")
        });

        let mut handles = vec![];

        for i in 0..5 {
            let handle = thread::spawn(move || {
                println!("线程:{i}:{}",*CONFIG);
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().unwrap();
        }

        // 多个线程访问时 只有一个线程会执行初始化闭包 其它线程如果遇到初始化正在进行 会等待
        // 初始化成功后 所有线程都可以读取同一份数据
        // 如果 LazyLock 的初始化闭包发生 panic，这个 LazyLock 就会被永久标记为中毒，后续访问也会 panic
    }


    
    pub fn two_main() {
        two_1();
        two_2();
    }

}


fn main() {
    one::one_main();
    two::two_main();

}