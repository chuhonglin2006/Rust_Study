// ============================================================================
// 第 34 课：迭代器（Iterator）
// ============================================================================
// 迭代器是按顺序逐个取出元素的工具，可以遍历数组、Vec、HashMap、字符串等，
// 还能做过滤、转换、求和、排序等操作。
//
// 【三个角色】
//   生产者：iter() / iter_mut() / into_iter()      从集合得到迭代器
//   适配器：map / filter / take / zip ...          迭代器 -> 新迭代器（惰性）
//   消费器：collect / sum / count / find ...       真正开始取元素，得到结果
//
// 【三种创建方式】
//   iter()        产生 &T      借用
//   iter_mut()    产生 &mut T  可变借用
//   into_iter()   产生 T       拿走所有权（针对 Vec 本身调用时）

mod one {
    // ------------------------------------------------------------------------
    // 一、什么是迭代器
    // ------------------------------------------------------------------------
    /// 什么是迭代器
    fn one_1() {
        let arr = [10, 20, 30, 40, 50];

        // 创建一个迭代器
        let iter = arr.iter();
        // 迭代器是"惰性"的：创建时什么都不做，真正取元素时才开始工作

        // 遍历迭代器
        for item in iter {
            // for 循环会不断调用 next()，直到返回 None
            print!("{item} ");
        }
        // 迭代器 : 一个能按照顺序逐个获取集合中元素的工具
        println!();
    }

    fn one_2() {
        // 三种创建迭代器的方式
        // 创建迭代器的方式

        // 1.不可变借用
        let vec = vec![1, 2, 3, 4, 5];

        //  创建不可变迭代器
        for item in vec.iter() {
            // 不会拿走 vec 的所有权，而是借用其中的元素
            print!("{item} ");
        }
        println!("{:?}", vec); // 原来的vec依旧可以使用

        // 2.可变借用
        let mut vec = vec![1, 2, 3, 4, 5];

        // 创建可变迭代器
        for item in vec.iter_mut() {
            *item += 1; // item 是 &mut i32，要先解引用 * 才能修改原来的值
        }
        println!("{:?}", vec);

        // 3.获取所有权
        let vec = vec![1, 2, 3, 4, 5];

        for item in vec.into_iter() {
            // 这里会获取vec中的所有权
            print!("{item}");
        }
        // println!("{:?}",vec); // 不能再使用vec了
        println!();
    }

    pub fn one_main() {
        one_1();
        one_2();
    }
}

mod two {
    // ------------------------------------------------------------------------
    // 二、Iterator trait 与 next()
    // ------------------------------------------------------------------------
    /// Iterator Trait : 迭代器的核心原理
    fn two_1() {
        // Rust中的 Iterator 定义了迭代器需要实现的方法 其中最重要的是 next()
        let arr = [1, 2, 3, 4, 5];
        let mut iter = arr.iter();
        print!("{:?} ", iter.next()); // arr.iter() 的元素类型是 &i32，打印出来是 Some(1)
        print!("{:?} ", iter.next());
        print!("{:?} ", iter.next());
        print!("{:?} ", iter.next());
        print!("{:?} ", iter.next());
        print!("{:?} ", iter.next()); // 第 6 次已经取完，打印 None
                                      // next 获取迭代器中的下一个元素，返回 Option<Self::Item>
                                      // Some(value) : 成功获取一个元素 None : 没有元素了
                                      // next() 必须使用mut
                                      // 每调用一次 next() 迭代器内部的位置就会向后移动一位会改变迭代器内部状态 所以需要可变变量
        print!("\n");
    }

    // 只要实现 next()，就自动获得 map、filter、sum 等大量默认方法
    // 例如：Counter { count: 0 }.map(|x| x * 2).sum::<u32>()  结果是 30
    // 自定义迭代器
    struct Counter {
        count: u32,
    }
    // 为Counter实现 Iterator
    impl Iterator for Counter {
        type Item = u32; // 关联类型 Item：指定迭代器产出的数据类型
                         // 实现 next 方法
        fn next(&mut self) -> Option<Self::Item> {
            // 计数器加1
            self.count += 1;

            // 如果超过 5 就结束迭代
            if self.count <= 5 {
                Some(self.count)
            } else {
                None
            }
        }
    }

    fn two_2() {
        let mut counter = Counter { count: 0 };
        print!("{:?} ", counter.next());
        print!("{:?} ", counter.next());
        print!("{:?} ", counter.next());
        print!("{:?} ", counter.next());
        print!("{:?} ", counter.next());
        print!("{:?} ", counter.next());
    }

    pub fn two_main() {
        two_1();
        two_2();
    }
}

mod three {
    // ------------------------------------------------------------------------
    // 三、迭代器适配器（惰性）
    // ------------------------------------------------------------------------
    /// 迭代器适配器 : 通过一个迭代器方法，对原来的迭代器进行转换，得到一个新的迭代器

    fn three_1() {
        // map 转换元素
        let vec = vec![1, 2, 3, 4, 5];
        let result: Vec<i32> = vec.iter().map(|x| *x * 2).collect(); // x 是 &i32；collect 需要知道目标类型，所以标注 Vec<i32>
        println!("{:?}", result);
        // map() 会把每个元素传给闭包，然后将闭包的返回值作为新的元素
        // map() 本身不会立即执行，后面需要使用 collect() 等消费迭代器的方法

        // 这里使用 collect 消费迭代器是因为 使用map后什么都没有发生 只是构建的流水线
        // collect 会不断调用 next 直到耗尽；它消耗的是迭代器，vec 本身只是被借用
    }

    fn three_2() {
        // filter : 过滤元素
        let vec = vec![1, 2, 3, 4, 5];

        let result: Vec<&i32> = vec.iter().filter(|x| **x > 3).collect();
        println!("{:?}", result);
        // iter() 产生 &i32 filter()的闭包接收的是元素的引用 所以这里的x是 &&i32 所以要两次解引用
        // filter 不会改变元素类型
    }

    fn three_3() {
        // filter_map() : 过滤 + 转换
        let vec = vec!["10", "20", "abc", "30"];

        let result: Vec<i32> = vec.iter().filter_map(|x| x.parse::<i32>().ok()).collect(); // parse 返回 Result，.ok() 把它转成 Option
        println!("{:?}", result);
        // 将字符串转为整数 然后在将Result类型转为 Option 如果转换成功得到 Some(value) 失败 None
        // filter_map：保留 Some 里的数据，丢弃 None（"abc" 被过滤掉）
    }

    fn three_4() {
        // enumerate() : 获取索引
        let vec = vec![1, 2, 3, 4, 5];
        for (index, value) in vec.iter().enumerate() {
            println!("{index}:{value}");
        }

        // take() : 获取前几个元素
        let result: Vec<&i32> = vec.iter().take(3).collect(); // 结果是 [1, 2, 3]
        println!("{:?}", result);

        // skip() : 跳过前几个元素
        let result: Vec<&i32> = vec.iter().skip(3).collect(); // 结果是 [4, 5]
        println!("{:?}", result);

        // chain() : 连接两个迭代器
        let a = [1, 2, 3];
        let b = [4, 5, 6];
        let result: Vec<i32> = a.iter().chain(b.iter()).copied().collect(); // copied() 把 &i32 复制成 i32
        println!("{:?}", result);

        // zip() : 组合两个迭代器
        let names = ["张三", "李四", "王五"];
        let ages = [18, 19, 20];
        for (name, age) in names.iter().zip(ages.iter()) {
            // 以较短的一方为准，多出来的元素会被丢弃
            print!("name:{name} age:{age} ");
            print!("\n");
        }
    }

    pub fn three_main() {
        three_1();
        three_2();
        three_3();
        three_4();
    }
}

mod four {
    // ------------------------------------------------------------------------
    // 四、消费器（立即执行）
    // ------------------------------------------------------------------------
    /// 迭代器消费器 : 迭代器消费器调用后会立即开始遍历数据

    fn four_1() {
        // collect : 收集数据
        let vec = vec![1, 2, 3, 4, 5];
        let result: Vec<i32> = vec.iter().map(|x| x * 2).collect();
        println!("{:?}", result);
        // collect 作用就是将迭代器中的元素收集到一个集合中

        // sum：求和（需要标注结果类型）
        let result: i32 = vec.iter().sum();
        println!("{result}");

        // product : 求积
        let result: i32 = vec.iter().product();
        println!("{result}");

        // count : 统计数量
        let result = vec.iter().count();
        println!("{result}");

        // any：有一个满足就返回 true，并立即停止（短路）
        let result = vec.iter().any(|x| *x == 1);
        println!("{result}");

        // all：全部满足才返回 true，遇到不满足的立即停止
        let result = vec.iter().all(|x| *x > 0);
        println!("{result}");

        // find：返回第一个符合条件的元素，类型是 Option<&i32>
        let result = vec.iter().find(|x| **x > 3);
        println!("{:?}", result);

        // position：返回下标 Option<usize>（下标从 0 开始，所以 3 的位置是 Some(2)）
        let result = vec.iter().position(|x| *x == 3);
        println!("{:?}", result);

        // max / min 返回 Option，因为迭代器可能是空的
        let max = vec.iter().max();
        let min = vec.iter().min();
        println!("{:?} {:?}", max, min);
    }

    pub fn four_main() {
        four_1();
    }
}

fn main() {
    one::one_main();
    two::two_main();
    three::three_main();
    four::four_main();
}
