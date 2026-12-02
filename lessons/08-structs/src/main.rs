// 不能写成 class User(Person)。struct 没有继承。
struct User {
    name: String,
    email: String,
}

impl User {
    fn new(name: &str, email: &str) -> User {
        User {
            name: String::from(name),
            email: String::from(email),
        }
    }

    fn greet(&self) -> String {
        format!("你好，我是{}（{}）", self.name, self.email)
    }
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("struct 把若干字段收成一个具体类型，impl 块负责给它定义方法和关联函数。");
    println!("关联函数（例如 new）不接收 self，通过类型名调用，用来构造实例。");
    println!("方法的第一个参数是 self、&self 或 &mut self，通过实例调用。");
    println!("Rust 的 struct 没有继承，不能从另一个 struct 派生并重写方法。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("最接近的是 class，只放数据时也可以用 dataclass。Python 的类可以继承，Rust 的 struct 不能继承另一个 struct。");
    println!("=== 跑起来看 ===");

    let user = User::new("小明", "xiaoming@example.com");
    println!("关联函数 new 写入的名字：{}", user.name);
    println!("方法 greet：{}", user.greet());
}
