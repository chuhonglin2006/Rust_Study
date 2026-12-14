mod info;
use info::*;
use std::io;
use std::io::Write;
use std::collections::HashMap;
use std::fs;

fn main() {
    // 无限操作 直到退出
    create::create_file().expect("文件创建失败");
    let mut map = create::create_hashmap();
    read_file::read_file(&mut map).expect("加载失败");
    loop {
        println!("1.添加学生\n2.查询信息\n3.修改学生信息\n4.删除学生\n5.退出");
        print!("请输入操作编号:");
        io::stdout().flush().unwrap();
        let mut choice:String = String::new();
        io::stdin().read_line(&mut choice).expect("读取失败");
        let choice = choice.trim().parse::<u32>();
        match choice {
            Ok(v) => {
                match v {
                    1 => {
                        print!("请输入姓名、年龄、成绩、教师、班级、学号:");
                        io::stdout().flush().unwrap();
                        let mut info:String = String::new();
                        io::stdin().read_line(&mut info).expect("读取失败");
                        let parts:Vec<&str> = info.split_whitespace().collect();
                        if parts.len() != 6 {
                            println!("需要6个字段,实际输入了{}个",parts.len());
                            continue;
                        }

                        let name = parts[0].to_string();

                        let age = match parts[1].parse::<u32>() {
                            Ok(v) => v,
                            Err(_) => {
                                println!("age字段输入无效");
                                continue;
                            }
                        };

                        let score = match parts[2].parse::<u32>() {
                            Ok(v) => v,
                            Err(_) => {
                                println!("score字段输入无效");
                                continue;
                            }
                        };

                        let teacher = parts[3].to_string();

                        let class = match parts[4].parse::<u32>() {
                            Ok(v) => v,
                            Err(_) => {
                                println!("class字段输入无效");
                                continue;
                            }
                        };

                        let student_id = match parts[5].parse::<i32>() {
                            Ok(v) => v,
                            Err(_) => {
                                println!("student_id字段输入无效");
                                continue;
                            }

                        };
                        create::create_student(&mut map, name, age, score, teacher, class, student_id);
                    }
                    2 => {
                        print!("请输入学号:");
                        io::stdout().flush().unwrap();
                        let mut student_id:String = String::new();
                        io::stdin().read_line(&mut student_id).expect("读取失败");
                        let student_id = student_id.trim().parse::<i32>();
                        match student_id {
                            Ok(v) => {
                                let data = map.get(&v);
                                match data {
                                    Some(s) => println!("{s}"),
                                    None => println!("学号不存在")
                                }
                            }
                            Err(_) => {
                                println!("输入有误");
                                continue;
                            }
                        }
                    }
                    3 => {
                        print!("请输入学生ID:");
                        io::stdout().flush().unwrap();
                        let mut student_id: String = String::new();
                        io::stdin().read_line(&mut student_id).expect("读取失败");
                        match student_id.trim().parse::<i32>() {
                            Ok(v) => {
                                if map.contains_key(&v) {
                                    print!("请输入要修改的字段:");
                                    io::stdout().flush().unwrap();
                                    let mut field: String = String::new();
                                    io::stdin().read_line(&mut field).expect("读取失败");

                                    // 修改成功才写回文件
                                    if change::change_info(v, field.trim(), &mut map) {
                                        if let Err(e) = save_all(&map) {
                                            println!("保存文件失败: {}", e);
                                        }
                                    }
                                } else {
                                    println!("学号不存在");
                                    continue;
                                }
                            }
                            Err(_) => {
                                println!("学号输入错误");
                                continue;
                            }
                        }
                    }
                    4 => {
                        print!("请输入要删除的学生ID:");
                        io::stdout().flush().unwrap();
                        let mut student_id:String = String::new();
                        io::stdin().read_line(&mut student_id).expect("读取失败");
                        let student_id= student_id.trim().parse::<i32>();
                        match student_id {
                            Ok(s) => {
                                if map.contains_key(&s) {
                                    let mut result: String = String::new();
                                    print!("你确定删除吗(Y/N):");
                                    io::stdout().flush().unwrap();
                                    io::stdin().read_line(&mut result).expect("读取失败");
                                    if matches!(result.trim(), "Y" | "y") {
                                        remove::remove_student(s, &mut map);
                                        println!("删除成功");
                                    } else {
                                        println!("取消删除");
                                        continue;
                                    }
                                }
                            }
                            Err(_) => {
                                println!("学号错误");
                            }
                        }
                    }
                    5 => {
                        println!("程序已退出");
                        break;
                    }
                    _ => {
                        println!("输入有误,请重试");
                        continue;
                    }
                }
            }
            Err(_) => {
                println!("输入有误,请重试");
                continue;
            }
        }
    }
}
fn save_all(students: &HashMap<i32, Students>) -> io::Result<()> {
    // HashMap 遍历顺序是随机的，先把 id 排序，保证每次写出的文件顺序一致
    let mut ids: Vec<_> = students.keys().collect();
    ids.sort();

    let items: Vec<String> = ids
        .iter()
        .map(|id| {
            let s = &students[id];
            format!(
                r#"  "{}": {{ "name": "{}", "age": {}, "score": {}, "teacher": "{}", "class": {} }}"#,
                id, s.name, s.age, s.score, s.teacher, s.class
            )
        })
        .collect();

    fs::write("../student.json", format!("{{\n{}\n}}\n", items.join(",\n")))
}