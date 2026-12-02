fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("Rust 不会由解释器直接逐行执行源码。cargo 会调用 rustc，先把程序编译成一个独立的可执行文件。");
    println!("编译通过之后，跑起来的是那个二进制，它不再回头读取 .rs 文件。");
    println!("所以改完代码要重新编译，改动才会进到下一次运行里。语法和类型问题也会在生成二进制之前被报出来。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("最接近的做法是 python hello.py：解释器读脚本、编成字节码，然后马上执行。");
    println!("Python 默认不会先产出一个可以单独拿走的二进制。错误往往要运行到那一行才出现，而不是在编译整个文件时一次性拦住。");

    println!("=== 跑起来看 ===");
    // Python: print("你好，Rust")
    println!("你好，Rust");
    // Python: n = 42; print(n)
    let number = 42;
    println!("数字：{}", number);
    // Python: ready = True; print(ready)  输出 True
    // Rust 的布尔字面量是小写 true / false
    let ready = true;
    println!("布尔：{}", ready);
}
