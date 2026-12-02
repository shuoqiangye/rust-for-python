enum Payload {
    Text(String),
    Point { x: i32, y: i32 },
}

fn show_payload(payload: &Payload) {
    match payload {
        Payload::Text(text) => println!("枚举变体 Text 携带字符串：{text}"),
        Payload::Point { x, y } => println!("枚举变体 Point 携带坐标：({x}, {y})"),
    }
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("枚举把一组互斥的情况收成同一个类型，每个变体还可以带上自己的数据。");
    println!("Option<T> 是标准库里的枚举，只有 Some(T) 和 None，用来表示有值或没有值。");
    println!("map 只在 Some 时变换里面的值，unwrap_or 在 None 时改用你给的默认值。");
    println!("值是否可能缺失因此写在类型上，调用方不能假装它一定存在。");
    println!();
    println!("=== Python 里有没有同等的东西 ===");
    println!("Python 用 None 表示没有值，但它只是一个单例，语言本身不强迫你在使用前检查。");
    println!("Python 没有这种封闭枚举。3.10 起的 match 可以按类或字面量做有限分支，标准库 enum 则只是命名常量。");
    println!("那些写法都不能让每个变体携带不同的数据，漏掉一种情况也不会在运行前被拒绝。");
    println!();
    println!("=== 跑起来看 ===");

    let found: Option<i32> = Some(10);
    let doubled = found.map(|n| n * 2);
    println!("Some(10) 经 map 乘二：{doubled:?}");
    println!("unwrap_or 在有值时给出：{}", doubled.unwrap_or(0));

    let missing: Option<i32> = None;
    let fallback = missing.map(|n| n * 2).unwrap_or(-1);
    println!("None 经 map 再 unwrap_or：{fallback}");

    let samples = [
        Payload::Text("你好".to_string()),
        Payload::Point { x: 3, y: 4 },
    ];
    for payload in &samples {
        show_payload(payload);
    }
}
