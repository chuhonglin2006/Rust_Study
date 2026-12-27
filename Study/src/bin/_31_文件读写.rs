// ============================================================================
// 第 31 课：文件读写
// ============================================================================
// Rust 的文件操作主要在 std::fs 和 std::io 两个模块里。文件操作随时可能失败
// （文件不存在、没有权限、磁盘满了……），所以几乎所有函数都返回 Result。
//
// 【本课内容】
//   1. fs::write / fs::read_to_string / fs::read  一行完成读写（适合小文件）
//   2. 用 io::Result 和 ? 处理错误
//   3. File + Read / Write trait                   更细的控制
//   4. OpenOptions                                 追加写入等自定义打开方式
//   5. BufReader / BufWriter                       带缓冲读写（大文件、频繁读写）
//
// 注意：hello.txt 用的是相对路径，相对的是【运行程序时所在的目录】，
// 在工作区根目录执行 cargo run，文件就生成在那个目录下。

mod first {
    // ------------------------------------------------------------------------
    // 一、最简单的方式：一次性读写
    // ------------------------------------------------------------------------
    // 最简单的方式 一行读 一行写
    use std::fs;

    pub fn func_1() {
        // 写入 文件不存在则创建 存在则覆盖
        fs::write("hello.txt", "Rust").unwrap(); // 文件名 + 内容（这里的 unwrap 表示失败就直接 panic，练习时可用）

        // 读取为 String（文件内容必须是合法的 UTF-8，否则返回 Err）
        let content = fs::read_to_string("hello.txt").unwrap();
        println!("{content}");

        // 读取为字节 Vec<u8>（任何文件都可以，比如图片）
        let bytes = fs::read("hello.txt").unwrap();
        println!("{:?}", bytes); // 打印每个字节的十进制值（"Rust" 的 UTF-8 编码是 82 117 115 116）
                                 // 打印二进制：{:08b} 表示二进制、宽度 8 位、不足补 0
        for byte in &bytes {
            print!("{:08b} ", byte);
        }
        println!();
    }
}

mod second {
    // ------------------------------------------------------------------------
    // 二、错误处理：io::Result 与 ?
    // ------------------------------------------------------------------------
    // 文件读写错误处理
    // 文件操作很容易失败 所以它们都返回 Result 使用 ? 运算符可以将错误向上传递
    use std::{fs, io};
    // io::Result<T> 是 Result<T, io::Error> 的别名
    fn read() -> io::Result<String> {
        fs::write("hello.txt", "Rust")?;
        let s = fs::read_to_string("hello.txt")?;
        Ok(s)
        // 函数返回 io::Result<T> 后，内部就能用 ? ：成功取出值，失败立刻把 Err 返回给调用者
    }

    // ? 只负责向上传递，最终总要有人处理：这里用 match 处理两种结果
    pub fn func_2() {
        match read() {
            Ok(s) => {
                println!("{s}")
            }
            Err(e) => {
                println!("读取失败:{e}")
            }
        }
    }
}

mod third {
    // ------------------------------------------------------------------------
    // 三、File：拿到文件句柄后再读写
    // ------------------------------------------------------------------------
    // 需要更多控制时 先拿到File 在配合Read Write 进行操作更灵活
    use std::fs::File;
    // write_all 来自 Write trait，read_to_string 来自 Read trait，
    // 必须把 trait 引入作用域，才能在 File 上调用这些方法
    use std::io::{Read, Write};

    pub fn func_3() -> std::io::Result<()> {
        // 创建文件 已经存在会被清空
        let mut file = File::create("hello.txt")?;
        file.write_all("hello\n".as_bytes())?; // 写入字节；as_bytes() 把 &str 转成 &[u8]，write_all 保证全部写完
        writeln!(file, "数字:{}", 42)?; // 像 println! 一样格式化写入

        // 打开文件 只读
        let mut file = File::open("hello.txt")?; // 这里用同名变量遮蔽了上面的 file
        let mut s = String::new();
        file.read_to_string(&mut s)?; // 把内容追加读进 s 中
        println!("{s}");
        Ok(())

        //文件离开作用域时自动关闭，不需要手动 close
    }
}

mod fourth {
    // ------------------------------------------------------------------------
    // 四、OpenOptions：自定义打开方式
    // ------------------------------------------------------------------------
    // 追加写入
    use std::fs::OpenOptions;
    use std::io::Write;
    pub fn func_4() -> std::io::Result<()> {
        // OpenOptions 用链式调用配置打开方式，常用选项：
        // read(true) 读、write(true) 写、append(true) 追加、
        // truncate(true) 清空、create(true) 不存在就创建
        let mut file = OpenOptions::new()
            .create(true) // 不存在创建
            .append(true) // 追加模式：写在文件末尾，不覆盖原内容
            .open("hello.txt")?;
        writeln!(file, "新的一行")?;
        Ok(())
    }
}

mod fifth {
    // ------------------------------------------------------------------------
    // 五、BufReader：逐行读取大文件
    // ------------------------------------------------------------------------
    // 当文件非常大时 不要一次性读进内存 需要逐行读取
    use std::fs::File;
    use std::io::{BufRead, BufReader};

    pub fn func_5() -> std::io::Result<()> {
        let file = File::open("hello.txt")?;
        let reader = BufReader::new(file); // 在内存里设缓冲区（默认 8KB），减少向操作系统请求读取的次数

        for (i, line) in reader.lines().enumerate() {
            // lines() 返回迭代器，每次给一行（已去掉换行符）；enumerate() 附带从 0 开始的序号
            let line = line?; // 读取的每一行都是Result类型
            println!("第{}行:{}", i + 1, line);
        }
        Ok(())
    }
}

mod six {
    // ------------------------------------------------------------------------
    // 六、BufWriter：带缓冲的写入
    // ------------------------------------------------------------------------
    // 同理，要频繁写入小块数据时用 BufWriter
    use std::fs::File;
    use std::io::{BufWriter, Write};

    fn func() -> std::io::Result<()> {
        let file = File::create("hello.txt")?;
        let mut writer = BufWriter::new(file);

        for i in 1..=1000 {
            writeln!(writer, "{i}")?;
        }
        writer.flush()?; // 把缓冲区剩余内容写出去；虽然 drop 时也会尝试写出，但那时的错误会被忽略
        Ok(())
    }

    pub fn func_6() {
        match func() {
            Ok(_) => {
                println!("写入成功")
            }
            Err(e) => {
                println!("写入失败:{e}")
            }
        }
    }
}

// expect 和 unwrap 类似，失败时 panic，并附带你给的提示文字
// 本课最后 func_6 会把 hello.txt 覆盖成 1~1000 这些行
fn main() {
    first::func_1();
    second::func_2();
    third::func_3().expect("读取失败");
    fourth::func_4().expect("写入失败");
    fifth::func_5().expect("读取失败");
    six::func_6();
}
