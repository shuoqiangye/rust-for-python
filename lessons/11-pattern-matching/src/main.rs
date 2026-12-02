enum Status {
    Ready,
    Busy(String),
    Offline,
}

fn describe(status: &Status) -> String {
    match status {
        Status::Ready => "就绪".to_string(),
        Status::Busy(task) => format!("忙碌，正在{task}"),
        Status::Offline => "离线".to_string(),
    }
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("match 按值的形状选择分支，而且必须覆盖每一种可能，漏写一个变体就编译失败。");
    println!("模式能把 Option 或枚举里携带的数据拆开，直接绑定成变量。");
    println!("if let 只写出你关心的那一种情况，其余走 else，适合不必逐项穷尽的时候。");
    println!();
    println!("=== Python 里有没有同等的东西 ===");
    println!("Python 3.10 起有 match/case，外观接近，但不做穷尽检查，漏掉的分支不会在运行前报错。");
    println!("更常见的仍是 if/elif，以及用 is None 判断空值。");
    println!("这些都靠人记得写全，解释器不会因为少了一种情况而拒绝运行。");
    println!();
    println!("=== 跑起来看 ===");

    for value in [Some(3), None] {
        match value {
            Some(n) => println!("match Option：Some 里是 {n}"),
            None => println!("match Option：None，没有值"),
        }
    }

    let current = Status::Busy("编译".to_string());
    if let Status::Busy(task) = &current {
        println!("if let 命中 Busy，任务是{task}");
    } else {
        println!("if let 没有命中 Busy");
    }

    let all = [
        Status::Ready,
        Status::Busy("写课".to_string()),
        Status::Offline,
    ];
    for status in &all {
        println!("match 枚举：{}", describe(status));
    }
}
