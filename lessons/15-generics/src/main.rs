fn largest<T: PartialOrd>(list: &[T]) -> &T {
    let mut largest = &list[0];
    for item in list {
        if item > largest {
            largest = item;
        }
    }
    largest
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("泛型让一份函数定义可以套到多种具体类型上。");
    println!(
        "编译器会为每一种实际用到的类型单独生成一份代码，这个过程叫单态化（monomorphization）。"
    );
    println!("尖括号里的约束，例如 T: PartialOrd，表示这个类型必须能比较大小。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("有相近的写法。Python 的 typing.TypeVar 只给类型检查器看，运行时还是同一份函数。");
    println!("Rust 单态化之后，i32 和 char 各有一份机器码，调用时不再做动态查找。");
    println!("=== 跑起来看 ===");

    let numbers = [34, 50, 25, 100, 65];
    let letters = ['y', 'm', 'a', 'q'];
    println!("i32 列表里最大的是 {}", largest(&numbers));
    println!("按字典序，char 列表里最大的是 {}", largest(&letters));
}
