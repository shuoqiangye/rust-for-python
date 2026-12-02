use std::env;
use std::fs;
use std::io::{self, Write};

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("这是一个很小的命令行程序，把结构体、Result 和迭代器放在一起用。");
    println!("它从参数里取一个路径，读出文件，再统计行数、词数和字节数，输出类似 wc。");
    println!("读文件可能失败，所以函数返回 Result，由 main 用 match 处理，而不是直接 panic。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("这和用 argparse 接收一个路径、再用 open 读文件做统计的脚本是同一类程序。");
    println!("打不开文件时 Python 抛异常，Rust 返回 Result。");
    println!("不传路径则统计内置示例，传入路径才会读取该文件。");

    println!("=== 跑起来看 ===");
    // Python:
    // parser.add_argument("path", nargs="?")
    // text = open(path, encoding="utf-8").read() if path else SAMPLE
    // print(text.count("\n"), len(text.split()), len(text.encode()))
    match env::args().nth(1) {
        Some(path) => match read_counts(&path) {
            Ok(counts) => print_counts(&path, &counts),
            Err(err) => {
                println!("打不开 {path}：{err}");
                println!("Result 接住了这次失败，打印之后正常结束，方便看错误路径。");
            }
        },
        None => {
            println!("没有路径参数，下面统计的是内置示例。传入路径参数则会读取那个文件。");
            let _ = io::stdout().flush();
            eprintln!("用法: cargo run -- <文件路径>");
            print_counts("内置示例", &analyze(SAMPLE));
        }
    }
}

const SAMPLE: &str = "所有权 借用 生命周期\n结构体 Result 迭代器";

struct Counts {
    lines: usize,
    words: usize,
    bytes: usize,
}

fn analyze(text: &str) -> Counts {
    Counts {
        lines: text.lines().count(),
        words: text.split_whitespace().count(),
        bytes: text.bytes().count(),
    }
}

fn read_counts(path: &str) -> io::Result<Counts> {
    let text = fs::read_to_string(path)?;
    Ok(analyze(&text))
}

fn print_counts(source: &str, counts: &Counts) {
    println!("来源: {source}");
    println!("行数: {}", counts.lines);
    println!("词数: {}", counts.words);
    println!("字节数: {}", counts.bytes);
}
