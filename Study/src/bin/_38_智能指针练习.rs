// ============================================================================
// 第 38 课：智能指针练习
// ============================================================================
// 练习一（mod tree）    ：Rc<RefCell<>> + Weak 实现父子关系的树
// 练习二（mod linklist）：Box 实现单向链表（push / pop / len / print）
//
// 【设计思路】
//   树  ：父节点"拥有"子节点（Rc），子节点只"知道"父节点（Weak），不会成环
//   链表：每个节点只有一个所有者（前一个节点），用 Box 就够了

mod tree {
    use std::cell::RefCell;
    use std::rc::{Rc, Weak};

    // ------------------------------------------------------------------------
    // 一、父子关系的树
    // ------------------------------------------------------------------------
    /// 父子关系的树 父 -> 子的强引用Rc 子 -> 父的弱引用Weak

    // 定义一个节点
    #[derive(Debug)] // Debug 打印到 Weak 时只显示 (Weak)，所以不会无限递归
    struct Node {
        value: i32,                  // 节点的值 存放 i32
        father: RefCell<Weak<Node>>, // 子 -> 父 弱引用
        son: RefCell<Vec<Rc<Node>>>, // 父 -> 子 强引用
    }
    /// Rc : 允许拥有多个所有者 父节点拥有子节点
    /// Weak : 不增加强引用计数器 避免父子互相持有导致环
    /// RefCell : 提供内部可变性 即使被Rc共享 也能在运行时修改 father和son

    impl Node {
        // 创建一个节点
        fn new(value: i32) -> Rc<Node> {
            // 返回 Rc<Node>，方便后面共享
            Rc::new(Node {
                value,
                father: RefCell::new(Weak::new()),
                son: RefCell::new(vec![]),
            })
        }

        // 添加子节点
        fn add_child(father: &Rc<Node>, son: Rc<Node>) {
            // son 按值传入，调用时传 Rc::clone，外面的变量还能继续用
            // 子节点记录父节点
            *son.father.borrow_mut() = Rc::downgrade(father);
            // 父节点持有子节点
            father.son.borrow_mut().push(son);
        }

        // 删除节点
        fn remove_child(father: &Rc<Node>, value: i32) {
            father.son.borrow_mut().retain(|s| {
                // retain：闭包返回 true 的元素保留，返回 false 的删除
                if s.value == value {
                    *s.father.borrow_mut() = Weak::new(); // 断开回溯
                    false
                } else {
                    true
                }
            });
        }

        // 获取节点深度
        // 沿着父指针一直向上走，走了几步深度就是几（根节点深度为 0）
        fn depth(node: &Rc<Node>) -> usize {
            let mut d = 0;
            let mut cur = node.father.borrow().upgrade(); // upgrade 把 Weak 变成 Option<Rc<Node>>
            while let Some(p) = cur {
                d += 1;
                cur = p.father.borrow().upgrade();
            }
            d
        }
    }

    pub fn tree_main() {
        let root = Node::new(1); // 创建根节点
        let son_1 = Node::new(2); // 子节点
        let son_2 = Node::new(3); // 子节点
        let son_3 = Node::new(4); // 子节点
        let son_4 = Node::new(5); // 子节点

        Node::add_child(&root, Rc::clone(&son_1)); // 添加子节点
        Node::add_child(&root, Rc::clone(&son_2)); // 添加子节点
        Node::add_child(&root, Rc::clone(&son_3)); // 添加子节点
        Node::add_child(&root, Rc::clone(&son_4)); // 添加子节点

        let grandson = Node::new(6);
        Node::add_child(&son_1, Rc::clone(&grandson)); // 把 grandson 挂在 son_1 下面

        println!("深度:{}", Node::depth(&son_4));
        println!("深度:{}", Node::depth(&grandson));

        // 通过子节点查询父节点
        let p = son_1.father.borrow().upgrade();
        println!("son_1的父节点:{:?}", p.map(|x| x.value)); // map 只取出父节点的值，打印 Some(1)

        // 通过父节点遍历子节点
        for c in root.son.borrow().iter() {
            println!("root的子节点:{}", c.value);
        }

        // 删除子节点
        Node::remove_child(&root, 2); // 删除值为 2 的子节点；变量 son_1 仍持有它，节点本身没有被释放
        for c in root.son.borrow().iter() {
            println!("root的子节点:{}", c.value);
        }
    }
}

mod linklist {
    /// 单向链表 每一个节点拥有下一个节点
    // ------------------------------------------------------------------------
    // 二、单向链表
    // ------------------------------------------------------------------------
    struct Node {
        // 节点
        value: i32,              // 这个节点的值
        next: Option<Box<Node>>, // 下一个节点；None 表示到了末尾
    }

    struct LinkList {
        // 链表
        head: Option<Box<Node>>,
        len: usize,
    }

    impl LinkList {
        fn nwe() -> Self {
            // 构造空链表（函数名应为 new，这里拼成了 nwe）
            // 创建一个链表
            LinkList { head: None, len: 0 }
        }

        fn push(&mut self, value: i32) {
            // 头部插入元素
            let new_node = Box::new(Node {
                value,
                next: self.head.take(), // take() 把旧的 head 拿出来、原位置留下 None，再交给新节点
            });
            self.head = Some(new_node);
            self.len += 1;
        }

        fn pop(&mut self) -> Option<i32> {
            // 头部弹出元素
            self.head.take().map(|node| {
                // 空链表时 take() 得到 None，map 直接返回 None
                self.head = node.next; // head 后移到下一个节点
                self.len -= 1;
                node.value
            })
        }

        fn len(&self) -> usize {
            // 获取链表长度
            self.len
        }

        fn print(&self) {
            // 打印整条链表
            let mut cur = &self.head; // 只借用，不转移所有权
            while let Some(node) = cur {
                print!("{} -> ", node.value);
                cur = &node.next; // 移到下一个节点
            }
            println!("None")
        }
    }

    pub fn linklist_main() {
        let mut list = LinkList::nwe(); // 创建一个链表

        list.push(1);
        list.push(2);
        list.push(3);
        list.push(4);
        list.push(5); // 头插法，所以顺序是 5 4 3 2 1

        list.print(); // 打印链表

        let a = list.pop(); // 弹出 Some(5)
        println!("{:?}", a);

        println!("{}", list.len()); // 获取长度
    }
}

fn main() {
    tree::tree_main();
    linklist::linklist_main();
}
