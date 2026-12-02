mod greeting;

use greeting::hello;

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("模块用来把代码拆开：mod 声明模块，pub 把条目公开，use 把路径引进当前作用域。");
    println!("同一包里的条目默认是私有的，别的模块要用就必须标成 pub。");
    println!("这里的 src/greeting.rs 就是模块 greeting，main 通过 use 调用它的公开函数。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("有。这对应 Python 的模块和包：一个 .py 文件是模块，带 __init__.py 的目录是包。");
    println!("Python 靠前导下划线约定“内部使用”；Rust 不写 pub 就真的不能从模块外访问。");
    println!("=== 跑起来看 ===");

    println!("{}", hello("Ferris"));
}
