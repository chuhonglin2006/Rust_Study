//! 有界通道练习 : 词频统计

use anyhow::{Context, Result};
use std::collections::HashMap;
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::sync::mpsc;
use std::thread;

/// 思路 : 建立三个线程 两个通道
/// 线程A : 打开、读取文件内容
/// 线程B : 处理线程A传输的内容
/// 线程C : 统计

fn statistical() -> Result<String> {
    // 通道A : 读取文件内容传输给处理线程
    let (read_send, read_recv) = mpsc::sync_channel::<String>(5);
    // 通道B : 将处理好的内容传输给统计线程
    let (process_send, process_recv) = mpsc::sync_channel::<String>(5);

    // 线程A : 打开、读取文件并且通过通道传输
    let read_handle = thread::spawn(move || -> Result<()> {
        let file = File::open("Study/data.txt").context("打开文件失败")?;
        let reader = BufReader::new(file);
        for line in reader.lines() {
            let text = line?;
            println!("读取:{text}");
            read_send.send(text)?;
        }
        println!("文件读取完毕");
        Ok(())
    });

    // 线程B : 获取线程A读取的内容并且处理
    let process_handle = thread::spawn(move || -> Result<()> {
        for line in read_recv {
            for word in line.split(',') {
                let word = word.trim();
                if word.is_empty() {
                    continue;
                }
                process_send.send(word.to_lowercase())?;
            }
        }
        println!("单词处理完成");
        Ok(())
    });

    // 线程C : 获取线程B处理完成的内容并统计
    let count_handle = thread::spawn(move || -> HashMap<String, usize> {
        let mut counts: HashMap<String, usize> = HashMap::new();
        for word in process_recv {
            // 给这个单词的计数加 1；如果还没有这个单词，先从 0 开始
            *counts.entry(word).or_insert(0) += 1;
        }
        counts
    });

    // 主线程 : 先取统计结果 在从上游向下游检查错误
    let counts = count_handle.join().expect("统计线程panic");
    let read_result = read_handle.join().expect("读取线程panic");
    process_handle.join().expect("处理线程panic")?;
    read_result?;

    // 按高到低排序
    let mut sorted: Vec<(String, usize)> = counts.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));

    let output = sorted
        .iter()
        .map(|(word, count)| format!("{word}:{count}"))
        .collect::<Vec<_>>()
        .join("\n");
    Ok(output)
}

fn main() {
    match statistical() {
        Ok(result) => {
            println!("统计结果:{result}");
        }
        Err(error) => {
            println!("出现错误:{error:#}");
        }
    }
}
