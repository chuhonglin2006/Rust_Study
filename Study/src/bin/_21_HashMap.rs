// HashMap 保存键值对 通过key查找value Key 不允许重复

use std::collections::HashMap;

fn main() {
    // 创建HashMap
    let mut score:HashMap<&str,i32> = HashMap::new();
    let value:HashMap<&str,i32> = HashMap::from([
        ("1",1),("2",2), ("3",3), ("4",4)
    ]); // 创建时带上初始值
    println!("{:?}\n{:?}",score,value);



    // 增加数据
    score.insert("张三",95);
    score.insert("李四",96);
    score.insert("王五",97);
    println!("{:?}",score); // Key不能重复 第二次插入会替换掉第一次的值

    // insert会返回一个Option 如果原来的Key不存在 返回None 存在 返回Some(旧值)
    let old = score.insert("张三",90);
    println!("{:?}",old);

    // 查询数据
    let mut score:HashMap<&str,i32> = HashMap::from([
        ("张三",90),("李四",85),("王五",95)
    ]);

    let result = score.get("张三");
    println!("{:?}",result);
    // get返回的类型是 Option<&v> 因为get只是借用集合中的数据 不拿走数据

    // 检查Key是否存在
    println!("{}",score.contains_key("张三"));
    println!("{}",score.contains_key("赵六"));

    // 修改数据
    if let Some(score) = score.get_mut("张三") {
        *score = 0;
    }
    println!("{:?}",score);
    // get_mut 返回Option<&mut V>  其中 &mut V 表示可变引用  *score 是解引用 然后修改HashMap中原来的值

    // 删除数据
    let result = score.remove("张三");
    println!("{:?}",result);
    println!("{:?}",score);
    // remove 会根据key找到对应数据并且删除 返回删除的value

    // 其它方法
    let mut score:HashMap<&str,i32> = HashMap::from([
        ("张三",90),("李四",85),("王五",95)
    ]);
    // 获取元素数量
    println!("{}",score.len());
    // 判断是否为空
    println!("{}",score.is_empty());
    // 清空
    score.clear();

}