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
    use std::{fs, io};
    use crate::Students;
    // 创建模块 主要作用 创建 hashmap 与添加学生
    pub fn create_hashmap() -> HashMap<i32,Students> {
        // 启动程序时调用一次 创建存放学生信息的hashmap
        // 存放规则 : 学号做为Key 学生信息做为Value
        let student_info_map:HashMap<i32,Students> = HashMap::new();
        student_info_map
    }

    pub fn create_file() -> io::Result<()> {
        fs::File::create("../student.json").expect("文件创建失败");
        Ok(())
    }

    fn write_student_to_file(student_id: i32, students: &Students) -> io::Result<()> {
        let path = "student.json";

        // 文件不存在或为空时，当作空对象
        let content = fs::read_to_string(path).unwrap_or_default();
        let trimmed = content.trim_end();
        let base = if trimmed.is_empty() { "{}" } else { trimmed };

        let end = base.rfind('}').ok_or_else(|| {
            io::Error::new(io::ErrorKind::InvalidData, "student.json 不是合法的 JSON 对象")
        })?;

        let before = base[..end].trim_end();
        let needs_comma = !before.ends_with('{');

        let entry = format!(
            r#"{{ "name": "{}", "age": {}, "score": {}, "teacher": "{}", "class": {} }}"#,
            students.name, students.age, students.score, students.teacher, students.class
        );

        let mut new_content = String::from(before);
        if needs_comma {
            new_content.push(',');
        }
        new_content.push_str(&format!("\n  \"{}\": {}\n}}\n", student_id, entry));

        fs::write(path, new_content)
    }

    pub fn create_student(map:&mut HashMap<i32,Students>,name:String,age:u32,score:u32,teacher:String,class:u32,student_id:i32) {
        // 添加学生函数 将学生添加到hashmap中

        // 检查学生是否存在
        let result = map.contains_key(&student_id);
        if result {
            println!("学生已存在");
        } else {
            let student:Students = Students {name,age,score,teacher,class};
            write_student_to_file(student_id, &student).expect("写入失败");
            map.insert(student_id,student);
            println!("添加成功")
        }
    }
}

pub mod read_file {
    // 程序启动时将学生信息解析加载到HashMap中
    use std::collections::HashMap;
    use std::fs::File;
    use std::io::{BufRead, BufReader};
    use crate::info::Students;

    fn parse_line(line: &str) -> Option<(i32, Students)> {
        let (key, value) = line.trim().trim_end_matches(',').split_once(':')?;
        let id: i32 = key.trim().trim_matches('"').parse().ok()?;
        let body = value.trim().strip_prefix('{')?.strip_suffix('}')?;
        let mut fields: HashMap<&str, &str> = HashMap::new();
        for pair in body.split(',') {
            let (k, v) = pair.split_once(':')?;
            fields.insert(k.trim().trim_matches('"'), v.trim().trim_matches('"'));
        }
        let student = Students {
            name: fields.get("name")?.to_string(),
            age: fields.get("age")?.parse().ok()?,
            score: fields.get("score")?.parse().ok()?,
            teacher: fields.get("teacher")?.to_string(),
            class: fields.get("class")?.parse().ok()?,
        };
        Some((id, student))
    }

    pub fn read_file(map: &mut HashMap<i32, Students>) -> std::io::Result<()> {
        let reader = BufReader::new(File::open("../student.json")?);
        let mut lines = reader.lines().skip(1).peekable();

        while let Some(line) = lines.next() {
            let line = line?;
            if lines.peek().is_none() {
                break; // 最后一行（`}`），丢掉
            }
            if line.trim().is_empty() {
                continue; // 跳过空行
            }
            if let Some((id, student)) = parse_line(&line) {
                map.insert(id, student);
            }
        }
        Ok(())
    }
}

pub mod remove {
    use std::collections::HashMap;
    use crate::Students;
    use std::fs;
    use std::io;
    // 删除学生模块

    // 删除成功返回 Ok(true)，id 不存在返回 Ok(false)
    fn delete_student_from_file(student_id: i32) -> io::Result<bool> {
        let path = "student.json";
        let content = fs::read_to_string(path)?;
        let prefix = format!("\"{}\":", student_id);

        let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
        let before = lines.len();
        lines.retain(|l| !l.trim_start().starts_with(&prefix));

        if lines.len() == before {
            return Ok(false); // 没找到这个 id
        }

        // 最后一行是 "}"，倒数第二行是现在的最后一条记录，它末尾不能有逗号
        if lines.len() >= 2 {
            let idx = lines.len() - 2;
            lines[idx] = lines[idx].trim_end().trim_end_matches(',').to_string();
        }

        fs::write(path, lines.join("\n") + "\n")?;
        Ok(true)
    }

    pub fn remove_student(student_id:i32,map:&mut HashMap<i32,Students>) {
        // 按照学号删除学生
        map.remove(&student_id);
        delete_student_from_file(student_id).expect("删除失败");
        }
    }

pub mod change {
    use std::collections::HashMap;
    use std::io::{self, Write};
    use crate::Students;

    // 提示并读取一行输入
    fn read_line(prompt: &str) -> String {
        print!("{}", prompt);
        io::stdout().flush().unwrap();
        let mut s = String::new();
        io::stdin().read_line(&mut s).expect("读取失败");
        s.trim().to_string()
    }

    // 修改成功返回 true，学生不存在 / 字段无效 / 输入无效返回 false
    pub fn change_info(student_id: i32, field: &str, map: &mut HashMap<i32, Students>) -> bool {
        let Some(info) = map.get_mut(&student_id) else {
            println!("学生不存在");
            return false;
        };

        // 先检查字段，无效就不用让用户输入了
        if !["name", "age", "score", "teacher", "class"].contains(&field) {
            println!("要修改的字段输入有误");
            return false;
        }

        let input = read_line("请输入要修改的值:");

        match field {
            "name" => info.name = input,
            "teacher" => info.teacher = input,
            _ => {
                // age / score / class 都是数字
                let Ok(v) = input.parse::<u32>() else {
                    println!("输入的内容无效");
                    return false;
                };
                match field {
                    "age" => info.age = v,
                    "score" => info.score = v,
                    _ => info.class = v,
                }
            }
        }

        println!("修改成功");
        true
    }
}



