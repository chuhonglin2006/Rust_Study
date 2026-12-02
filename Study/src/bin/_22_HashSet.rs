// HashSet 只保存元素本省 不允许重复

use std::collections::HashSet;

fn main() {
    // 创建一个HashSet
    let student_1:HashSet<&str> = HashSet::new(); // 创建空
    let student_2:HashSet<&str> = HashSet::from([
        "张三","李四","王五"
    ]); // 创建带初始值
    println!("{:?}",student_1);
    println!("{:?}",student_2);

    // 插入数据
    let mut set:HashSet<i32> = HashSet::new();
    set.insert(10);
    set.insert(20);
    set.insert(30);
    set.insert(10); // 如果插入了重复的元素 会被忽略
    println!("{:?}",set);
    println!("{}",set.insert(40)); // insert返回bool 来判断是否插入成功

    // 判断元素是否存在
    println!("{}",set.contains(&10)); // 传入的是元素的引用
    println!("{}",set.contains(&90));
    // HashSet 没用Value 所以不能使用键值查询

    // 删除元素
    let result = set.remove(&10);
    println!("{result}"); // remove() 返回 bool true成功删除 false元素不存在删除失败

    // 遍历
    for item in &set {
        print!("{item} ");
    }

    // 其它方法

    // 获取元素数量
    println!("{}",set.len());
    // 判断是否为空
    println!("{}",set.is_empty());
    // 清空
    set.clear();
}