fn parse_i32(text: &str) -> Result<i32, String> {
    text.parse::<i32>()
        .map_err(|_| format!("「{text}」不是整数"))
}

fn double_parsed(text: &str) -> Result<i32, String> {
    let n = parse_i32(text)?;
    Ok(n * 2)
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("Result<T, E> 表示一次操作要么成功得到 T，要么失败并带上原因 E。");
    println!("解析失败这类预期中的问题用返回值传递，不靠抛出异常。");
    println!("? 遇到 Err 就从当前函数返回，遇到 Ok 就把里面的值取出来，于是错误沿调用链向上传递。");
    println!();
    println!("=== Python 里有没有同等的东西 ===");
    println!("Python 用 try/except 处理失败。int(「abc」) 会抛出 ValueError。");
    println!("异常可以穿过多层函数，直到有人接住；调用方就算不写 except，程序也照样能启动。");
    println!("错误要跑到那一行才出现，类型上看不出这个函数可能失败。");
    println!();
    println!("=== 跑起来看 ===");

    for text in ["21", "abc"] {
        match double_parsed(text) {
            Ok(n) => println!("解析「{text}」成功，? 取出数值后得到两倍 {n}"),
            Err(e) => println!("解析「{text}」失败，? 把错误传上来：{e}"),
        }
    }
}
