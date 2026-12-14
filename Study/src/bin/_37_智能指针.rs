/// 智能指针不仅能指向数据 还能管理数据内存 共享数据 实现内部可变性 多个对象之间共享所有权

mod one {
    use std::ops::Deref;

    /// 智能指针的基本使用

    fn one_1() {
        // Box智能指针 : 堆内存分配
        // Box 将数据存储在堆（Heap）上，而不是直接存储在栈（Stack）上

        let mut num = Box::new(100); // 创建一个智能指针 通常拥有它所指向的数据 并负责管理相关资源
        println!("{num}");  // 自动解引用
        println!("{}",*num); // 手动解引用

        // 修改数据
        *num = 10;
        println!("{num}");

        // Box<T> 遵循 Rust 的所有权规则
        let a = num;
        // println!("{num}"); // num已经失去所有权了
        println!("{a}");
    }

    fn one_2() {
        // Box与 递归数据结构
        #[allow(dead_code)] // 消除警告
        enum List { // 定义一个链表
            Cons(i32, Box<List>), // Cons表示一个节点 i32表示存储的数据 Box<List>表示下一个节点
            Nil
        // Rust 在编译时需要确认每种类型大小 List中直接包含另一个List 那么编译器无法确认需要多大的内存
        }
        let _list = List::Cons(
            10,Box::new(List::Cons(
                20,Box::new(List::Cons(
                    30,Box::new(List::Nil)
                ))
            ))
        );
    }

    fn one_3() {
        // Deref Trait : 自定义解引用行为
        struct MyBox<T>(T);

        impl <T> MyBox<T> {
            fn new(value:T) -> MyBox<T> {
                MyBox(value)
            }
        }

        // 实现 Deref
        impl<T> Deref for MyBox<T> {
            type Target = T; // 表示解引用后得到的目标类型是 T
            fn deref(&self) -> &Self::Target {
                &self.0 // 返回函数内部的引用
            }
        }

        let a = MyBox::new(10);
        println!("{}",*a);
    }

    fn one_4() {
        // Drop Trait : 自定义清理行为
        struct Student {
            name:String
        }

        impl Drop for Student {
            fn drop(&mut self) {
                println!("学生{}的资源正在释放",self.name);
            }
        }

        let _a = Student {
            name:String::from("张三")
        };
        println!("运行中");
        // 当 a 离开这个函数的作用域时 Rust会自动调用 drop 释放资源

        // 手动释放
        use std::mem::drop;
        let b = Student {
            name:String::from("李四")
        };
        println!("开始");
        drop(b);
        // drop(b) 会将b的所有权移动到 drop函数中 使它提前被释放 后面不能在使用a了
        println!("结束");
    }




    pub fn one_main() {
        one_1();
        one_2();
        one_3();
        one_4();

    }
}

mod two {
    /// Box中的数据只有一个所有者 如果我们希望多个变量共同拥有一份数据 就要使用 Rc<T>
    /// Rc 是引用计数器 : 允许多个变量共同拥有一份数据 并记录当前有多少个所有者
    use std::rc::Rc;

    fn two_1() {
        // 基本使用
        let a = Rc::new(String::from("Rust")); // 创建一个Rc<String>

        let b = Rc::clone(&a); // 创建新的Rc所有者 它们指向的是同一份堆内存，而不是复制三份 String

        let c = Rc::clone(&a);
        // Rc::clone() 并不是将内部的值深度复制一份 而是创建一个新的Rc所有者 让新的Rc指向原来的数据 强引用计数器 +1
        // 它的开销通常远小于复制大型数据

        println!("{a} {b} {c}");

        // 查看Rc的引用计数器
        println!("{}",Rc::strong_count(&a));

        let num_1 = Rc::new(10);
        println!("{}",Rc::strong_count(&num_1)); // 1

        let num_2 = Rc::clone(&num_1);
        println!("{}",Rc::strong_count(&num_1)); // 2
        drop(num_2); // 销毁 num_2 计数器 -1

        // 当最后一个强引用被释放时，Rc 才会释放内部数据

        // 默认情况下 Rc内部的数据是不能修改的
        let _d = Rc::new(10);
        // *d = 1;
        // 因为多个所有者可能同时访问这份数据 如果允许其中一个所有者随意修改，就会产生数据竞争式的访问问题
    }


    pub fn two_main() {
        two_1();
    }
}

mod three {
    /// RefCell : 内部可变性  即使外层变量没有声明为 mut，仍然可以在满足运行时借用规则的前提下修改内部数据
    use std::cell::RefCell;
    use std::rc::Rc;

    fn three_1() {
        let a = RefCell::new(10);

        // 获取可变借用
        *a.borrow_mut() = 20; // a未声明mut 但是RefCell将借用规则的检查从编译阶段转移到了运行阶段
        println!("{}",a.borrow());


        // borrow()    获取不可变借用    Ref<T>
        // borrow_mut()    获取可变借用    RefMut<T>
        let b = RefCell::new(String::from("Rust"));

        // 获取不可变借用
        let bb = b.borrow();
        println!("{bb}");
        // bb 离开作用域后 才可以安全的获取可变借用

        // 修改数据
        let hello = RefCell::new(String::from("Hello "));
        {
            let mut h = hello.borrow_mut(); // 这里获取了一个可变借用
            h.push_str("Tom"); // 修改了这个可变借用 当 h 离开作用域时 可变借用结束 才能调用 borrow
        }
        println!("{}",hello.borrow());
        // 如果没使用这个作用域 可以通过编译 但是会panic 此时获取了可变借用 又获取不可变借用  违反了 Rust 的借用规则
        // RefCell 并不是取消了 Rust 的借用规则，而是把检查时间从编译时转移到了运行时
    }

    fn three_2() {
        // 如果不希望程序因为借用冲突直接 panic可以使用 try_borrow() 和 try_borrow_mut()
        let a = RefCell::new(100);

        let _b = a.borrow();

        match a.try_borrow_mut() {
            Ok(mut value) => {
                *value = 200;
            }
            Err(e) => {
                println!("借用失败:{e}");
            }
        };
    }

    fn three_3() {
        // Rc与RefCell 的组合 多个所有者共同拥有数据 允许在运行时修改内部数据

        // 创建一个可共享的可修改的数据
        let a = Rc::new(RefCell::new(100));

        // 创建第二个所有者
        let b = Rc::clone(&a);

        // 创建第三个所有者
        let c = Rc::clone(&a);

        // 通过b修改数据
        *b.borrow_mut() = 200;
        // 通过c修改数据
        *c.borrow_mut() += 10;
        // 通过a查看数据
        println!("{}",a.borrow());
    }

    pub fn three_main() {
        three_1();
        three_2();
        three_3();
    }
}

mod four {
    /// Cell : 简单的内部可变性 Cell<T> 和 RefCell<T> 都属于内部可变性工具 它们的区别在于使用方式
    use std::cell::Cell;

    fn four_1() {
        let a = Cell::new(100);
        println!("{}",a.get()); // 获取内部的值
        a.set(200); // 替换内部的值
        println!("{}",a.get());
        // get() 要求内部类型实现 Copy
    }
    //Cell 和 RefCell 的区别
    // 对比	                    Cell          RefCell
    // 修改方式	             get()、set()   borrow_mut()
    // 是否运行时检查借用冲突	    不需要	       需要
    // 适合的数据	          通常是简单的Copy类型  各种类型
    // 是否可能因借用冲突 panic	不会	           会
    pub fn four_mian() {
        four_1();

    }
}

mod five {
    use std::cell::RefCell;
    use std::ffi::c_long;
    use std::rc::{Rc, Weak};

    /// Weak : 弱引用
    /// Rc 通过引用计数器管理数据 如果两个Rc互相引用 就会出现内存泄露
    /// A拥有B B拥有A A、B的计数都无法归零 内存无法释放
    /// Weak与Rc的区别 : 不拥有数据 不增加强引用计数 不能阻止数据释放 访问内部数据需要升级

    fn five_1() {
        // Weak 的基本使用
        let a = Rc::new(100);

        // 创建弱引用
        let b:Weak<i32> = Rc::downgrade(&a);

        println!("强引用:{}",Rc::strong_count(&a));
        println!("弱引用:{}",Rc::weak_count(&a));

        // 升级 Weak 能访问内部数据
        if let Some(c) = b.upgrade() {
            // b.upgrade() : 尝试将弱引用升级为强引用 返回 Option<Rc<T>>
            println!("数据:{c}");
        }
    }

    fn five_2() {
        // Weak 解决引用循环
        // 假设一个父节点 一个子节点 父节点拥有子节点 子节点需要知道父节点是 谁如果两边都使用Rc 就可能会出现循环引用
        // 可以改为 父节点通过Rc拥有子节点 子节点通过Weak指向父节点

        struct Node {
            value: i32,
            // 父节点 : 使用弱引用
            parent: RefCell<Weak<Node>>,
            // 子节点 : 使用强引用
            son: RefCell<Vec<Rc<Node>>>
        }

        // 创建父节点
        let parent = Rc::new(Node {
            value:1,
            parent:RefCell::new(Weak::new()),
            son:RefCell::new(Vec::new())
        });
        // 创建子节点
        let son = Rc::new(Node {
            value:2,
            parent:RefCell::new(Weak::new()),
            son:RefCell::new(Vec::new())
        });

        // 父节点拥有子节点
        parent.son.borrow_mut().push(Rc::clone(&son));
        // 子节点通过Weak指向父节点
        *son.parent.borrow_mut() = Rc::downgrade(&parent);

        // 获取父节点
        if let Some(p) = son.parent.borrow().upgrade() {
            println!("父节点的值:{}",p.value);
        };
    }





    pub fn five_main() {
        five_1();
        five_2();

    }
}










fn main() {
    one::one_main();
    two::two_main();
    three::three_main();
    four::four_mian();
    five::five_main();

}