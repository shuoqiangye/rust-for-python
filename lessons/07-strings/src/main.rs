fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("Rust 把拥有缓冲的 String 和借用文本的 &str 分成两种类型，底层都是 UTF-8 字节。");
    println!("String 可以增长，例如用 push_str 追加；&str 只是某一段字节的视图，字符串字面量就属于它。");
    println!("整数下标对准的是字节而不是 Unicode 字符，因此不能像取数组元素那样得到一个 char，要逐个字符就去迭代 chars。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("有，但是只有一种 str：不可变的 Unicode 文本。s[0] 得到的就是一个字符，并没有分成拥有数据的 String 和借用视图 &str。");
    println!("=== 跑起来看 ===");

    let literal: &str = "字面量";
    println!("字面量是 &str：{literal}");

    let mut owned = String::from("你好，Rust");
    {
        let slice: &str = &owned[0..6];
        println!("&owned[0..6] 切出「{slice}」（6 个字节，2 个字符）");
    }
    // let ch = owned[0]; // 编译失败：String 不能用整数下标取出 char。
    // &owned[0..1] 能通过编译，但运行时会 panic，因为 1 落在字符「你」的字节中间。

    owned.push_str("！");
    println!("push_str 之后：{owned}");

    let made = format!("{owned} 来自 format!");
    println!("format! 生成新的 String：{made}");

    let sample = "你好";
    println!(
        "「{sample}」字节长度 {}，字符数 {}。第一个字节是 {}，并不是字符「你」。",
        sample.len(),
        sample.chars().count(),
        sample.as_bytes()[0]
    );
    let mut shown = String::new();
    for (i, ch) in sample.chars().enumerate() {
        if i > 0 {
            shown.push('、');
        }
        shown.push(ch);
    }
    println!("按字符迭代，而不是按下标取：{shown}");
}
