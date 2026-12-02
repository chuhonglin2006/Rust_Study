// BTreeMap 与 HashMpa一样 都是按照键值对保存数据 但是 BTreeMap会按照Key大小自动排序

use std::collections::BTreeMap;

fn main() {
    let score_1:BTreeMap<i32,char> = BTreeMap::new(); // 创建一个空BTreeMap
    let score_2:BTreeMap<i32,char> = BTreeMap::from([
        (3,'C'),(1,'A'),(2,'B')
    ]);
    println!("{:?}",score_1);
    println!("{:?}",score_2);

    // 插入数据
    let mut map:BTreeMap<i32,&str> = BTreeMap::new();

    map.insert(41,"a");
    map.insert(21,"b");
    map.insert(43,"c");
    map.insert(52,"d");
    map.insert(12,"a");
    map.insert(12,"e"); // 如果key已经存在 替换对应的value
    println!("{:?}",map);

    // 查询数据
    println!("{:?}",map.get(&41)); // 返回的是Option<&V>

    // 修改数据
    if let Some(value) = map.get_mut(&41) {
        *value = "aaa";
    }
    println!("{:?}",map.get(&41));

    // 删除数据
    let result = map.remove(&41);
    println!("{:?}",result);


    // 遍历map
    for (k,v) in &map {
        println!("{k}:{v}");
    }

    // 常用方法
    println!("{}",map.contains_key(&41)); // 判断key是否存在
    println!("{:?}",map.first_key_value()); // 获取最小key value
    println!("{:?}",map.last_key_value()); // 获取最大key value
    println!("{}",map.len()); // 获取元素数量
    map.clear(); // 清空



    // 重点 entry().or_insert()
    let mut score:BTreeMap<&str,i32> = BTreeMap::new();
    score.insert("张三",98);
    score.insert("李四",89);
    score.insert("王五",90);

    // 如果赵六不存在 就插入0
    score.entry("赵六").or_insert(0);
    println!("{:?}",score);
    // entry() 获取对应位置的入口
    // or_insert() 没有就插入 有就使用原来的数据
    let result = score.entry("张三").or_insert(0);
    println!("{result}");

    // or_insert() 返回的是 &mut v Value的可变引用 可以直接修改它

    // insert()会转移所有权 如果insert后还想继续使用 可以使用clone 但是一些简单类型会自动 Copy


}