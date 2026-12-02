// 动态数组: 可变长度的数组 存放位置: 堆



fn main() {
    let mut v1:Vec<i32> = Vec::new(); // 创建一个空Vec 需要指定类型
    let v2:Vec<i32> = vec![1,2,3]; // 直接带初始值
    let v3:Vec<i32> = vec![0;5]; // 重复填充 5个0
    let v4:Vec<i32> = Vec::with_capacity(100); // 预分配容量
    let v5:Vec<i32> = (1..=5).collect(); // 从迭代器收集 [1,2,3,4,5]

    v1.push(1); // 向v1中放入一个10 末尾
    v1.push(2);
    println!("{:?} {:?} {:?} {:?} {:?}", v1, v2, v3, v4, v5);


    // 增删元素
    let mut v:Vec<i32> = Vec::new();
    v.push(1); // 尾部添加
    v.insert(1,2); // 在指定下标插入

    let last = v.pop(); // 弹出尾部元素 Some()
    let x = v.remove(0); // 删除指定下标元素 并且返回
    println!("{:?} {:?}",last,x);

    v.extend([1,2,3,4,5,6]); // 批量添加
    v.truncate(4); // 只保留前4个
    println!("{:?}",v);
    v.clear(); // 清空
    // pop() 返回 Option<T>，因为空 Vec 没东西可弹
    // remove 和 insert 需要移动后面的元素，是 O(n) 操作；push / pop 均摊 O(1)
    // 下标越界时，remove / insert 会 panic


    // 访问元素
    let v:Vec<i32> = vec![1,2,3,4,5];
    // 1.通过下标访问 越界会panic
    println!("{} {} {} {} {}",v[0],v[1],v[2],v[3],v[4]);
    // println!("{}",v[100]); // 越界 panic

    // 2.get访问 返回Option 越界返回None
    match v.get(11) {
        Some(x) => println!("找到:{x}"),
        None => println!("下标越界")
    }


    // 遍历
    let mut v:Vec<i32> = vec![1,2,3,4,5];

    // 1.不可变借用遍历 v后面还能继续使用
    for x in &v {
        print!("{x}");
    }
    println!();

    // 2.可变借用遍历
    for x in &mut v {
        *x += 1; // 要使用* 解引用
    }
    println!("{:?}",v);

    // 3.带下标遍历
    for (i,x) in v.iter().enumerate() {
        println!("第{i}个是{x}");
    }

    // 4.消耗所有权遍历 v之后不能使用
    for x in v {
        print!("{x}");
    }

    // 所有权与借用规则
    let mut v:Vec<i32> = vec![1,2,3];

    let first = &v[1];
    // v.push(4); // 编译报错
    // push时如果容量不够Vec会重新分配一块更大的内存把旧数据搬过去旧内存被释放这时first指向的就是已释放的内存悬垂引用
    println!("{first}"); // 先使用在修改
    v.push(4);
    let first = v[0]; // 或者直接拷贝
    println!("{first}");


    // 常用操作
    let mut v = vec![5, 3, 8, 1, 9, 2];

    // 1.查询
    println!("{}", v.len()); // 数组长度
    println!("{}", v.is_empty()); // 是否为空
    println!("{}", v.contains(&8)); // 查询是否包含指定元素

    // 2.排序
    v.sort(); // 从小到大排序
    v.reverse(); // 反转
    v.sort_by(|a,b| b.cmp(a)); // 自定义排序

    // 3.去重 需要先排序只去相邻重复
    let mut d = vec![1, 1, 2, 2, 3, 1];
    d.dedup();

    // 条件保留
    v.retain(|&x| x > 2);

    // 切片
    let s = &v[0..3];
    println!("{:?}",v);
    println!("{:?}",s);
}