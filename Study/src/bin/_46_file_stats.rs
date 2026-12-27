//! 文件统计

use anyhow::{Context, Result};
use std::{io, thread};
use std::sync::mpsc;
use std::fs::File;
use std::io::{Read, Write};
use walkdir::WalkDir;
use std::path::PathBuf;
use sha2::{Digest, Sha256};


/// 遍历线程(遍历文件、发送文件) -> 工作线程(读取文件、处理文件) -> 主线程(统计文件)


struct FileStat {
    path: PathBuf,
    size: u64,
    lines: u64,
    sha256: String,
}

fn worker() -> Result<()> {

    // 遍历线程 -> 工作线程通道
    let (traversal_send,traversal_recv) = mpsc::sync_channel::<PathBuf>(3);
    // 工作线程 -> 主线程通道
    let (work_send,work_recv) = mpsc::sync_channel::<Result<FileStat>>(3);


    let traversal_handle = thread::spawn(move || -> Result<()> {
        // 遍历文件线程
        let mut folder:String = String::new();
        print!("请输入文件夹路径:");
        io::stdout().flush()?; // 刷新控制台
        io::stdin().read_line(&mut folder).context("读取失败")?;

        let dir_path = PathBuf::from(folder.trim().trim_matches('"'));

        if !dir_path.is_dir() {
            anyhow::bail!("不是有效的文件夹:{}",dir_path.display());
        }
        for entry in WalkDir::new(dir_path) {
            match entry {
                Ok(e) if e.file_type().is_file() => {
                        traversal_send.send(e.into_path())?;
                    }
                Ok(_) => {}
                Err(error) => {
                    eprintln!("遍历出错:{error}");
                }
            }
        }
        Ok(())
    });

    fn process_file(path: PathBuf) -> Result<FileStat> {
        // 文件处理函数
        let mut file = File::open(&path)?;
        let mut hasher = Sha256::new();
        let mut buf = vec![0u8; 64 * 1024];
        let (mut size, mut lines, mut last) = (0u64, 0u64, b'\n');

        loop {
            let n = file.read(&mut buf)?;
            if n == 0 {
                break;
            }
            let chunk = &buf[..n];
            size += n as u64;
            lines += chunk.iter().filter(|&&b| b == b'\n').count() as u64;
            last = chunk[n - 1];
            hasher.update(chunk);
        }
        if last != b'\n' {
            lines += 1;
        }

        let sha256 = hasher.finalize().iter().map(|b| format!("{b:02x}")).collect();
        Ok(FileStat { path, size, lines, sha256 })
    }

    let process_handle = thread::spawn(move || -> Result<()> {
        // 数据处理线程
        for path in traversal_recv {
            let result = process_file(path.clone())
                .with_context(|| format!("处理失败:{}",path.display()));
            work_send.send(result)?;
        }
        Ok(())
    });

    // 主线程
    let mut stats = Vec::new();
    let mut  failed = 0;
    for result in work_recv {
        match result {
            Ok(stat) => {
                stats.push(stat)
            }
            Err(error) => {
                eprintln!("{error:#}");
                failed += 1;
            }
        }
    }
    process_handle.join().expect("处理线程panic")?;
    traversal_handle.join().expect("遍历线程panic")?;


    stats.sort_by(|a, b| b.size.cmp(&a.size));

    let total_size: u64 = stats.iter().map(|s| s.size).sum();
    let total_lines: u64 = stats.iter().map(|s| s.lines).sum();
    println!("总计: {} 个文件, {total_size} 字节, {total_lines} 行, 失败 {failed} 个",stats.len());

    for (i, s) in stats.iter().enumerate() {
        println!(
            "{}. {} 字节  {} 行  {}  {}",
            i + 1,
            s.size,
            s.lines,
            s.sha256,
            s.path.display()
        );
    }
    Ok(())
}

fn main() {
    match worker() {
        Ok(_) => {
            println!("文件处理完毕,按回车键退出")
        }
        Err(error) => {
            println!("错误:{error:#},按回车键退出")
        }
    }
    let _ = io::stdin().read_line(&mut String::new());
}