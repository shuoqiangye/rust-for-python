fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("闭包是可以捕获外层变量的匿名函数。");
    println!("编译器按捕获方式给它实现 Fn、FnMut 或 FnOnce：只读捕获且能反复调用的是 Fn。");
    println!("要改捕获的值用 FnMut，把捕获的值拿走、只能调用一次的是 FnOnce。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("有。Python 的 lambda 和嵌套函数同样能捕获外层变量。");
    println!("Rust 把能不能改、能不能调用第二次写成 Fn、FnMut、FnOnce，在编译期就检查。");
    println!("=== 跑起来看 ===");

    let bonus = 10;
    let add_bonus = |score: &i32| score + bonus;
    let scores = [80, 90, 70];
    let boosted: Vec<i32> = scores.iter().map(add_bonus).collect();
    println!("每个分数都加上捕获的 {bonus}");
    println!("加分后：{}、{}、{}", boosted[0], boosted[1], boosted[2]);
}
