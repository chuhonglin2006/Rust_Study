// ============================================================
// 第 22 课：HashSet
// ============================================================
// HashSet 只保存"元素本身"（没有 value），元素不允许重复，数据是无序的。
// 常用于：去重、判断某个元素是否存在。

use std::collections::HashSet;

fn main() {
    // ---------- 创建 HashSet ----------
    let student_1: HashSet<&str> = HashSet::new(); // 创建空的
    let student_2: HashSet<&str> = HashSet::from(["张三", "李四", "王五"]); // 创建带初始值的
    println!("{:?}", student_1); // {}
    println!("{:?}", student_2); // 顺序不固定

    // ---------- 插入数据 ----------
    let mut set: HashSet<i32> = HashSet::new();
    set.insert(10);
    set.insert(20);
    set.insert(30);
    set.insert(10); // 重复插入会被忽略，集合里仍只有一个 10
    println!("{:?}", set);
    println!("{}", set.insert(40)); // insert 返回 bool：true 表示插入成功（原来没有），false 表示已存在

    // ---------- 判断元素是否存在 ----------
    println!("{}", set.contains(&10)); // true。传入的是元素的"引用"
    println!("{}", set.contains(&90)); // false
                                       // HashSet 没有 value，所以不能像 HashMap 那样"通过键取值"，只能判断存不存在

    // ---------- 删除元素 ----------
    let result = set.remove(&10);
    println!("{result}"); // remove 返回 bool：true 成功删除，false 元素不存在、删除失败

    // ---------- 遍历 ----------
    for item in &set {
        print!("{item} ");
    }
    println!();

    // ---------- 集合运算（HashSet 的强项）----------
    let a: HashSet<i32> = HashSet::from([1, 2, 3]);
    let b: HashSet<i32> = HashSet::from([2, 3, 4]);
    // 交集：两边都有的元素。结果是迭代器，因为无序，所以收集后排序再打印
    let mut inter: Vec<_> = a.intersection(&b).collect();
    inter.sort();
    println!("交集:{:?}", inter); // [2, 3]
                                  // 并集：两边所有的元素（去重）
    let mut uni: Vec<_> = a.union(&b).collect();
    uni.sort();
    println!("并集:{:?}", uni); // [1, 2, 3, 4]
                                // 差集：在 a 中、但不在 b 中的元素
    let mut diff: Vec<_> = a.difference(&b).collect();
    diff.sort();
    println!("差集:{:?}", diff); // [1]

    // ---------- 其它方法 ----------
    // 获取元素数量
    println!("{}", set.len());
    // 判断是否为空
    println!("{}", set.is_empty());
    // 清空
    set.clear();
}
