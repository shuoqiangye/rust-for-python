trait Summary {
    fn summarize(&self) -> String;
}

struct NewsArticle {
    headline: String,
    author: String,
}

impl Summary for NewsArticle {
    fn summarize(&self) -> String {
        format!("{}，作者：{}", self.headline, self.author)
    }
}

struct Tweet {
    username: String,
    content: String,
}

impl Summary for Tweet {
    fn summarize(&self) -> String {
        format!("@{}：{}", self.username, self.content)
    }
}

fn notify(item: &impl Summary) {
    println!("通知：{}", item.summarize());
}

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("trait 是一组方法的约定。类型实现这个 trait 之后，就可以按这组方法来使用。");
    println!("函数参数写成 impl Summary 时，任何实现了 Summary 的类型都能传进去。");
    println!("调用哪一份实现，在编译期就根据具体类型定下来。");
    println!("=== Python 里有没有同等的东西 ===");
    println!("有。Python 的 typing.Protocol、abc.ABC，以及不声明接口直接调用的鸭子类型，都是在说“有这些方法就能用”。");
    println!(
        "不同的是，Python 多在运行时才发现缺方法；Rust 的 trait 在编译期就必须实现，否则编译失败。"
    );
    println!("=== 跑起来看 ===");

    let article = NewsArticle {
        headline: String::from("Rust 1.83 发布"),
        author: String::from("编辑部"),
    };
    let tweet = Tweet {
        username: String::from("ferris"),
        content: String::from("trait 把行为说清楚了"),
    };
    notify(&article);
    notify(&tweet);
}
