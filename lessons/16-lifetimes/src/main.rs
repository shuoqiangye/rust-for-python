fn longer<'a>(x: &'a str, y: &'a str) -> &'a str {
    if x.len() > y.len() {
        x
    } else {
        y
    }
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("生命周期是写在引用旁边的名字，用来标明这次借用可以活多久。");
    println!("longer 上的 'a 表示：返回的字符串引用，不会比两个参数里更短的那个活得更久。");
    println!("编译器经常能自动省略生命周期，只有它推不出借用关系时才需要像这样手写。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("没有。Python 用垃圾回收释放对象，不需要标注一个借用能活多久。");
    println!("=== 跑起来看 ===");

    let left = "你好";
    let right = "你好，世界";
    println!("更长的是：{}", longer(left, right));
}
