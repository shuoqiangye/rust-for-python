fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("let 创建一个绑定，把名字连到一个值上。默认这个绑定不可变，之后不能再给它赋值。");
    println!("如果后面还要改这个值，就写成 let mut。重新赋值时类型必须和原来一致。");
    println!("想换成另一种类型时，再用 let 声明同名的新绑定，这叫遮蔽：新绑定盖住旧绑定，不是原地修改。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("Python 的赋值一直是重新绑定名字。变量天生就可以指向新值，也没有 mut 这种标记。");
    println!("所以 Python 里 x = 1 之后可以写 x = \"hi\"。Rust 里不可变的 let 再赋值会编译失败；换类型要靠遮蔽，而不是给旧绑定赋值。");

    println!("=== 跑起来看 ===");
    // Python: counter = 0; counter += 1
    let mut counter = 0;
    counter += 1;
    println!("可变计数：{}", counter);

    // Python: value = 1; value = "一"
    // 名字重新指向另一个对象，类型可以变。Rust 里这是两次 let，第二次遮蔽第一次。
    let value = 1;
    println!("遮蔽前：{}", value);
    let value = "一";
    println!("遮蔽后：{}", value);

    let fixed = 10;
    // fixed = 11;
    // 上面那行不能留在程序里：fixed 没有 mut，再次赋值会编译失败。
    // Python 里 fixed = 10 然后再写 fixed = 11 是合法的，因为名字随时可以重新绑定。
    println!("不可变绑定保持为：{}", fixed);
}
