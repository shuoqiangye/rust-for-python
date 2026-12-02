fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("所有权规则要求每个值在任一时刻只有一个所有者。");
    println!("把 String 传给函数，所有权会移进函数，调用处的变量随之失效。");
    println!("若两处都要留下这份文本，就先 clone 出独立的一份，再把另一份移走。");
    println!("整数实现了 Copy，传参时复制的是值，原来的变量仍然可用。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("没有。Python 的变量持有对象引用，内存靠垃圾回收释放，赋值和传参都不会把值移走。");
    println!("=== 跑起来看 ===");

    let name = String::from("小明");
    consume(name);
    // name 的所有权已经移进 consume。取消下一行注释会编译失败：use of moved value: `name`。
    // println!("再次使用 name：{name}");

    let city = String::from("杭州");
    let kept = city.clone();
    consume(city);
    println!("clone 留住了原来的文本：{kept}");

    let score: i32 = 95;
    pass_int(score);
    println!("整数是 Copy，调用后原来的分数还在：{score}");
}

fn consume(value: String) {
    println!("函数收到被移进来的 String：{value}");
}

fn pass_int(n: i32) {
    println!("函数收到 i32 的副本：{n}");
}
