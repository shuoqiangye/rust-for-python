fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("借用是在不转移所有权的前提下，临时使用别人的值。");
    println!("共享引用 &T 只能读，同一时刻可以有很多个。");
    println!("可变引用 &mut T 可以改内容，但同一时刻只能有一个，并且不能和共享引用同时存在。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("没有同等的东西。Python 传参传的是对象引用，函数里既可以读也可以改，编译器不会限制同时有几个写入者。");
    println!("=== 跑起来看 ===");

    let mut message = String::from("你好");
    read_text(&message);
    append_world(&mut message);
    read_text(&message);

    let left = &message;
    let right = &message;
    println!("多个共享引用同时存在：{left} | {right}");
    // left、right 还要在上面使用时，不能再借出 &mut。下面两行一起取消注释会编译失败。
    // append_world(&mut message);
    // println!("{left}");
}

fn read_text(text: &String) {
    println!("共享引用 &String 读到：{text}");
}

fn append_world(text: &mut String) {
    text.push_str("，世界");
}
