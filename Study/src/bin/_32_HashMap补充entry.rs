/// 补充 : entry Api
/// entry(key) 会查找一个key 返回一个Entry枚举 有两种状态
/// Occupied：key 已存在    Vacant：key 不存在
/// 它的好处是只查一次哈希表，就能完成"有就改，没有就插入


mod one {
    use std::collections::hash_map::Entry;
    use std::collections::HashMap;

    pub fn one_1() {
        // or_insert 没有就插入默认值
        let mut scores: HashMap<&str, i32> = HashMap::new();
        let result = scores.entry("Tom").or_insert(0);
        // key 存在时不会覆盖旧值 如果key不存在 插入新值
        println!("{result}");
        // or_insert返回的是 &mut v (值的可变引用) 所以可以直接修改
        *result = 100;
        println!("{:?}",scores);
    }

    pub fn one_2() {
        // or_default 使用类型的默认值
        let mut count:HashMap<&str,i32> = HashMap::new();
        count.entry("1").or_default();
        println!("{:?}",count);
    }

    pub fn one_3() {
        // or_insert_with 初始计算代价太大时使用
        // or_insert(x) 里的 x 不管 key 存不存在都会先计算如果初始值创建成本高用闭包可以懒计算只有 key 不存在时才执行
        let mut cache:HashMap<u32,String> = HashMap::new();
        let _v = cache.entry(1).or_insert_with(|| {
            println!("计算中...");
            "1的结果".to_string()
        });
        println!("{:?}",cache);

        cache.entry(1).or_insert_with(|| {
            println!("计算中...");
            "不会用到".to_string()
        });
    }

    pub fn one_4() {
        // and_modify 存在就修改 不存在就插入
        let mut stock: HashMap<&str, i32> = HashMap::new();
        stock.insert("张三",80);

        // and_modify与or_inser配合使用
        stock.entry("张三").and_modify(|value| *value += 20).or_insert(1);
        println!("{:?}",stock);
    }

    pub fn one_5() {
        // 直接使用 Occupied 和 Vacant
        let mut map:HashMap<&str,i32> = HashMap::new();

        map.insert("张三",80);

        match map.entry("张三") {
            // key存在
            Entry::Occupied(mut entry) => {
                println!("学生已存在:{}",entry.get()); // get获取值
                entry.insert(100); // insert修改值
            }

            // key不存在
            Entry::Vacant(entry) => {
                println!("学生不存在");
                entry.insert(90); // 插入新值
            }
        }
        println!("{:?}",map);
        // 常用方法 :
        //    方法	                              作用
        // entry.get()	                    获取已经存在的值的不可变引用
        // entry.get_mut()	                获取已经存在的值的可变引用
        // entry.insert(value)	            修改已经存在的值
        // entry.remove()	                删除已经存在的键值对
        // entry.key()	                    获取 Key 的引用
        // entry.insert(value)（Vacant）	    插入新值
    }
}




















fn main() {
    one::one_1();
    one::one_2();
    one::one_3();
    one::one_4();
    one::one_5();

}