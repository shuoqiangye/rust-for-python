fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("迭代器把“怎样逐个取出元素”和“对每个元素做什么”分开。");
    println!("iter 只借出元素，map 负责变换，filter 负责筛选，这几步默认先不计算。");
    println!("等到 collect 或 for 真正消费时才执行，collect 可以把结果收成一个新的 Vec。");
    println!();
    println!("=== Python 里有没有同等的东西 ===");
    println!("列表推导式可以一次写完筛选和变换，生成器表达式以及带 yield 的函数则是惰性的。");
    println!("for 循环两边都有，用来逐个取出元素。");
    println!("Python 不会在类型里标出这条流水线的每一步，少写一层也不会在运行前被拦住。");
    println!();
    println!("=== 跑起来看 ===");

    let nums = vec![1, 2, 3, 4, 5, 6];
    let evens_doubled: Vec<i32> = nums
        .iter()
        .filter(|n| **n % 2 == 0)
        .map(|n| *n * 2)
        .collect();
    println!("filter 偶数再 map 乘二，collect 成 Vec：{evens_doubled:?}");

    for n in nums.iter() {
        println!("for 遍历 iter()：{n}");
    }
}
