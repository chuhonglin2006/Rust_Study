// ============================================================
// 第 21 课：HashMap
// ============================================================
// HashMap 保存"键值对"，通过 key 快速查找 value。
// Key 不允许重复；数据是【无序】的（遍历顺序不固定）。

use std::collections::HashMap; // HashMap 不在预导入里，需要手动引入

fn main() {
    // ---------- 创建 HashMap ----------
    let mut score: HashMap<&str, i32> = HashMap::new(); // 空的，key 是 &str，value 是 i32
    let value: HashMap<&str, i32> = HashMap::from([("1", 1), ("2", 2), ("3", 3), ("4", 4)]); // 创建时带上初始值
    println!("{:?}\n{:?}", score, value); // 因为无序，多次运行 value 的打印顺序可能不同

    // ---------- 增加数据 ----------
    score.insert("张三", 95);
    score.insert("李四", 96);
    score.insert("王五", 97);
    println!("{:?}", score); // Key 不能重复，同一个 key 第二次插入会替换掉第一次的值

    // insert 会返回一个 Option：
    // 如果原来这个 Key 不存在，返回 None；如果存在，返回 Some(旧值)
    let old = score.insert("张三", 90);
    println!("{:?}", old); // Some(95)

    // ---------- 查询数据 ----------
    let mut score: HashMap<&str, i32> = HashMap::from([("张三", 90), ("李四", 85), ("王五", 95)]);

    let result = score.get("张三");
    println!("{:?}", result); // Some(90)
    // 【修正】原注释写的 Option<&v> 应为 Option<&V>（V 是值的类型）：
    // get 返回的是 Option<&V>，因为 get 只是"借用"集合中的数据，不拿走数据

    // 检查 Key 是否存在
    println!("{}", score.contains_key("张三")); // true
    println!("{}", score.contains_key("赵六")); // false

    // ---------- 修改数据 ----------
    if let Some(score) = score.get_mut("张三") {
        *score = 0; // 解引用后赋值，直接修改 HashMap 里原来的值
    }
    println!("{:?}", score);
    // get_mut 返回 Option<&mut V>，&mut V 是可变引用；
    // *score 是解引用，通过它修改 HashMap 中原来的值
    // （括号里的 score 是新绑定的变量，遮蔽了外面的 HashMap 变量，只在 if let 块内有效）

    // ---------- 删除数据 ----------
    let result = score.remove("张三");
    println!("{:?}", result); // Some(0)
    println!("{:?}", score);
    // remove 会根据 key 找到对应数据并删除，返回被删除的 value（Option）

    // ---------- 遍历 ----------
    // 【补充】遍历得到的是 (&key, &value)，注意顺序是不固定的
    for (name, s) in &score {
        println!("{name}:{s}");
    }

    // ---------- 其它方法 ----------
    let mut score: HashMap<&str, i32> = HashMap::from([("张三", 90), ("李四", 85), ("王五", 95)]);
    // 获取元素数量
    println!("{}", score.len()); // 3
    // 判断是否为空
    println!("{}", score.is_empty()); // false
    // 清空
    score.clear();
    // 想要"按 key 排序"的键值对，用下一课之后的 BTreeMap
}
