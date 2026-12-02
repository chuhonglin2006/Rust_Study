// 存放、创建、删除、修改学生信息文件

use std::fmt;



// 学生结构体
pub struct Students {
    pub name: String,    // 姓名
    pub age: u32,        // 年龄
    pub score: u32,      // 成绩
    pub teacher: String, // 教师
    pub class: u32,      // 班级
}

impl fmt::Display for Students {
    // 自定义输出实现
    fn fmt(&self,f:&mut fmt::Formatter) -> fmt::Result {
        write!(f,"姓名:{},年龄:{},成绩:{},教师:{},班级:{}",
        self.name,self.age,self.score,self.teacher,self.class
        )
    }
}

pub mod create {
    use std::collections::HashMap;
    use crate::Students;
    // 创建模块 主要作用 创建 hashmap 与添加学生
    pub fn create_hashmap() -> HashMap<i32,Students> {
        // 启动程序时调用一次 创建存放学生信息的hashmap
        // 存放规则 : 学号做为Key 学生信息做为Value
        let student_info_map:HashMap<i32,Students> = HashMap::new();
        student_info_map
    }


    pub fn create_student(map:&mut HashMap<i32,Students>,name:String,age:u32,score:u32,teacher:String,class:u32,student_id:i32) {
        // 添加学生函数 将学生添加到hashmap中

        // 检查学生是否存在
        let result = map.contains_key(&student_id);
        if result {
            println!("学生已存在");
        } else {
            let student:Students = Students {name,age,score,teacher,class};
            map.insert(student_id,student);
            println!("添加成功")
        }
    }
}

pub mod remove {
    use std::collections::HashMap;
    use crate::Students;
    // 删除学生模块
    pub fn remove_student(student_id:i32,map:&mut HashMap<i32,Students>) {
        // 按照学号删除学生
        map.remove(&student_id);
        }
    }

pub mod change {
    use std::collections::HashMap;
    use std::io;
    use crate::Students;
    use std::io::Write;

    // 修改学生信息模块
    pub fn change_info(student_id:i32, field:String, map:&mut HashMap<i32,Students>) {
            // 匹配要修改的字段
            match field.as_str() {
                "name" => {
                    print!("请输入要修改的值:");
                    io::stdout().flush().unwrap(); // 刷新缓冲区
                    let mut new_name:String = String::new();
                    io::stdin().read_line(&mut new_name).expect("读取失败"); // 读取一行
                    // 去除输入末尾的换行符
                    let new_name = new_name.trim().to_string();
                    // 修改数据
                    if let Some(info) = map.get_mut(&student_id) {
                        info.name = new_name;
                        println!("修改姓名成功");
                    }
                }
                "age"=> {
                    print!("请输入要修改的值:");
                    io::stdout().flush().unwrap();
                    let mut new_age:String = String::new();
                    io::stdin().read_line(&mut new_age).expect("读取失败");
                    if let Some(info) = map.get_mut(&student_id) {
                        let new_age = new_age.trim().parse::<u32>();
                        match new_age {
                            Ok(v) => {
                                info.age = v;
                                println!("修改年龄成功");
                            }
                            Err(_) => {
                                println!("输入的内容无效");
                            }
                        }
                    }
                }
                "score" => {
                    print!("请输入要修改的值:");
                    io::stdout().flush().unwrap();
                    let mut new_score:String = String::new();
                    io::stdin().read_line(&mut new_score).expect("读取失败");
                    if let Some(info) = map.get_mut(&student_id) {
                        let new_score = new_score.trim().parse::<u32>();
                        match new_score {
                            Ok(v) => {
                                info.score = v;
                                println!("修改分数成功");
                            }
                            Err(_) => {
                                println!("输入的内容无效");
                            }
                        }
                    }
                }
                "teacher" => {
                    print!("请输入要修改的值:");
                    io::stdout().flush().unwrap();
                    let mut new_teacher:String = String::new();
                    io::stdin().read_line(&mut new_teacher).expect("读取失败");
                    let new_teacher = new_teacher.trim().to_string();
                    if let Some(info) = map.get_mut(&student_id) {
                        info.teacher = new_teacher;
                        println!("修改教师成功");
                    }
                }
                "class" => {
                    print!("请输入要修改的值:");
                    io::stdout().flush().unwrap();
                    let mut new_class:String = String::new();
                    io::stdin().read_line(&mut new_class).expect("读取失败");
                    if let Some(info) = map.get_mut(&student_id) {
                        let new_class = new_class.trim().parse::<u32>();
                        match new_class {
                            Ok(v) => {
                                info.class = v;
                                println!("修改班级成功");
                            }
                            Err(_) => {
                                println!("输入的值无效");
                            }
                        }
                    }
                }
                _ => {
                    println!("要修改的字段输入有误")
                }
            }
        }
    }





