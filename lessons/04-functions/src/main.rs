fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("fn 用来定义函数。参数和返回值的类型都写在签名里，调用时按这个签名传入参数。");
    println!("函数体里带分号的是语句，执行完不留下值。不带分号的表达式会产出一个值。");
    println!("要返回结果时，常见写法是让最后一行成为一个表达式，而不是写 return。需要提前退出时仍然可以用 return。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("对应的是 def。Python 用 return 交出结果；如果一条路径上没有 return，得到的是 None。");
    println!("Rust 的返回类型是签名的一部分，最后一个表达式必须和它对得上。该加的分号没加、不该加的加了，都会在编译期报错，而不是运行时变成 None。");

    println!("=== 跑起来看 ===");
    // Python:
    // def double(n):
    //     result = n * 2
    //     return result
    let doubled = double(21);
    println!("纯函数 double(21) = {}", doubled);

    // Python: def min_max(a, b): return (a, b) if a < b else (b, a)
    let (low, high) = min_max(8, 3);
    println!("元组：较小的是 {}，较大的是 {}", low, high);
}

fn double(n: i32) -> i32 {
    let result = n * 2; // 语句。和 Python 里的 result = n * 2 一样，只是绑定一个名字
    result // 表达式，相当于 return result。这里如果加上分号，就不再返回 i32
}

fn min_max(a: i32, b: i32) -> (i32, i32) {
    // if / else 本身是表达式，两个分支都给出一个元组，所以函数末尾不用写 return
    // Python 里要写成 return (a, b) if a < b else (b, a)
    if a < b { (a, b) } else { (b, a) }
}
