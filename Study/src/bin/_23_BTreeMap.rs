// ============================================================
// 第 23 课：BTreeMap
// ============================================================
// BTreeMap 与 HashMap 一样，都是按"键值对"保存数据，
// 区别是：BTreeMap 会按照 Key 的大小【自动排序】，遍历时是从小到大。
// 代价：查找/插入比 HashMap 稍慢（O(log n)），而且 Key 必须能比较大小（实现 Ord）。
// 【修正】原注释把 HashMap 拼成了 HashMpa

use std::collections::BTreeMap;

fn main() {
    // ---------- 创建 ----------
    let score_1: BTreeMap<i32, char> = BTreeMap::new(); // 创建一个空 BTreeMap
    let score_2: BTreeMap<i32, char> = BTreeMap::from([(3, 'C'), (1, 'A'), (2, 'B')]);
    println!("{:?}", score_1); // {}
    println!("{:?}", score_2); // {1: 'A', 2: 'B', 3: 'C'}，不管怎么放进去，打印都是按 key 排好序的

    // ---------- 插入数据 ----------
    let mut map: BTreeMap<i32, &str> = BTreeMap::new();

    map.insert(41, "a");
    map.insert(21, "b");
    map.insert(43, "c");
    map.insert(52, "d");
    map.insert(12, "a");
    map.insert(12, "e"); // 如果 key 已经存在，替换对应的 value（12 对应的 "a" 被换成 "e"）
    println!("{:?}", map); // {12: "e", 21: "b", 41: "a", 43: "c", 52: "d"}

    // ---------- 查询数据 ----------
    println!("{:?}", map.get(&41)); // 返回 Option<&V>：Some("a")。注意参数要传引用 &41

    // ---------- 修改数据 ----------
    if let Some(value) = map.get_mut(&41) {
        *value = "aaa"; // 通过可变引用修改
    }
    println!("{:?}", map.get(&41)); // Some("aaa")

    // ---------- 删除数据 ----------
    let result = map.remove(&41); // 返回被删除的 value
    println!("{:?}", result); // Some("aaa")

    // ---------- 遍历 map（按 key 从小到大）----------
    for (k, v) in &map {
        println!("{k}:{v}");
    }

    // ---------- 常用方法 ----------
    println!("{}", map.contains_key(&41)); // 判断 key 是否存在：false（刚被删除了）
    println!("{:?}", map.first_key_value()); // 获取最小的 key 及其 value：Some((12, "e"))
    println!("{:?}", map.last_key_value()); // 获取最大的 key 及其 value：Some((52, "d"))
    println!("{}", map.len()); // 获取元素数量：4
    map.clear(); // 清空

    // 【补充】范围查询：只有有序的 BTreeMap 才能做到
    let ranged: BTreeMap<i32, &str> = BTreeMap::from([(1, "a"), (2, "b"), (3, "c"), (4, "d")]);
    for (k, v) in ranged.range(2..4) {
        println!("范围内 {k}:{v}"); // 2:b  3:c（左闭右开）
    }

    // ---------- 重点：entry().or_insert() ----------
    let mut score: BTreeMap<&str, i32> = BTreeMap::new();
    score.insert("张三", 98);
    score.insert("李四", 89);
    score.insert("王五", 90);

    // "如果赵六不存在，就插入 0"
    score.entry("赵六").or_insert(0);
    println!("{:?}", score);
    // entry() ：获取这个 key 对应位置的"入口"（不管存不存在）
    // or_insert()：没有就插入给定的值，有就保留原来的数据
    let result = score.entry("张三").or_insert(0); // 张三已存在，所以保持 98，不会被改成 0
    println!("{result}"); // 98

    // or_insert() 返回的是 &mut V（value 的可变引用），可以直接修改它
    // 这正好用来做"计数"，是非常经典的用法：
    let text = "apple banana apple cherry banana apple";
    let mut count: BTreeMap<&str, i32> = BTreeMap::new();
    for word in text.split_whitespace() {
        // 没出现过就插入 0，然后通过 &mut 解引用 +1
        *count.entry(word).or_insert(0) += 1;
    }
    println!("{:?}", count); // {"apple": 3, "banana": 2, "cherry": 1}

    // insert() 会转移 key / value 的所有权。如果 insert 之后还想继续使用，可以先 clone；
    // 但整数等简单类型会自动 Copy（复制），不需要 clone
}
