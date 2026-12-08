mod first {
    // 最简单的方式 一行读 一行写
    use std::fs;

    pub fn func_1() {
        // 写入 文件不存在则创建 存在则覆盖
        fs::write("hello.txt","Rust").unwrap(); // 文件名 + 内容

        // 读取为String
        let content = fs::read_to_string("hello.txt").unwrap();
        println!("{content}");

        // 读取为字节
        let bytes = fs::read("hello.txt").unwrap();
        println!("{:?}",bytes); // utf-8 转换为 10进制
        // 二进制
        for byte in &bytes {print!("{:08b} ", byte);}
        println!();
    }
}

mod second {
    // 文件读写错误处理
    // 文件操作很容易失败 所以它们都返回 Result 使用 ? 运算符可以将错误向上传递
    use std::{fs,io};
    fn read() -> io::Result<String> {
        fs::write("hello.txt","Rust")?;
        let s = fs::read_to_string("hello.txt")?;
        Ok(s)
        // 当函数返回 io::Result<类型> 后 函数里面就能使用 ? 处理错误时使用 match
    }

    pub fn func_2() {
        match read() {
            Ok(s) => {println!("{s}")}
            Err(e) => {println!("读取失败:{e}")}
        }
    }
}

mod third {
    // 需要更多控制时 先拿到File 在配合Read Write 进行操作更灵活
    use std::fs::File;
    use std::io::{Read,Write};

    pub fn func_3() ->std::io::Result<()> {
        // 创建文件 已经存在会被清空
        let mut file = File::create("hello.txt")?;
        file.write_all("hello\n".as_bytes())?; // 写入
        writeln!(file, "数字:{}",42)?; // 像 println! 一样格式化写入

        // 打开文件 只读
        let mut file = File::open("hello.txt")?;
        let mut s = String::new();
        file.read_to_string(&mut s)?;
        println!("{s}");
        Ok(())

        //文件离开作用域时自动关闭，不需要手动 close
    }
}

mod fourth {
    // 追加写入
    use std::fs::OpenOptions;
    use std::io::Write;
    pub fn func_4() -> std::io::Result<()> {
        let mut file = OpenOptions::new()
            .create(true) // 不存在创建
            .append(true) // 追加模式
            .open("hello.txt")?;
        writeln!(file,"新的一行")?;
        Ok(())
    }
}

mod fifth {
    // 当文件非常大时 不要一次性读进内存 需要逐行读取
    use std::fs::File;
    use std::io::{BufRead,BufReader};

    pub fn func_5() -> std::io::Result<()> {
        let file = File::open("hello.txt")?;
        let reader = BufReader::new(file);

        for (i,line) in reader.lines().enumerate() {
            let line = line?; // 读取的每一行都是Result类型
            println!("第{}行:{}",i+1,line);
        }
        Ok(())
    }
}

mod six {
    // 同理，要频繁写入小块数据时用 BufWriter
    use std::fs::File;
    use std::io::{BufWriter,Write};

    fn func() -> std::io::Result<()> {
        let file = File::create("hello.txt")?;
        let mut writer = BufWriter::new(file);

        for i in 1..=1000 {
            writeln!(writer,"{i}")?;
        }
        writer.flush()?;  // 确保缓冲区内容真正写入磁盘
        Ok(())
    }

    pub fn func_6() {
        match func() {
            Ok(_) => {println!("写入成功")}
            Err(e) => {println!("写入失败:{e}")}
        }
    }
}


fn main() {
    first::func_1();
    second::func_2();
    third::func_3().expect("读取失败");
    fourth::func_4().expect("写入失败");
    fifth::func_5().expect("读取失败");
    six::func_6();
}

