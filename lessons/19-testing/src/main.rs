fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("Rust 可以把单元测试和被测代码写在同一个文件里。");
    println!("tests 模块标上 #[cfg(test)] 之后，只有 cargo test 会编译它，普通 cargo run 的二进制里没有这些测试。");
    println!("测试函数再标上 #[test]，用 assert_eq! 比较期望值和实际值；两边不一样，这条测试就失败，并打印出两个值。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("这就是 pytest 或 unittest：把纯函数单独调一遍，再用断言核对结果。");
    println!("assert_eq! 类似 pytest 改写过的 assert actual == expected，失败时会把期望值和实际值一起打印出来。");

    println!("=== 跑起来看 ===");
    // Python:
    // def word_count(text):
    //     return len(text.split())
    //
    // def test_word_count():
    //     assert word_count("单元 测试 写在 cfg 里") == 5
    println!("main 里只是调用函数。真正的 assert_eq! 在 tests 模块中，执行 cargo test 才会跑。");
    let text = "单元 测试 写在 cfg 里";
    println!("word_count({text:?}) = {}", word_count(text));
}

// Python: def word_count(text): return len(text.split())
fn word_count(text: &str) -> usize {
    text.split_whitespace().count()
}

#[cfg(test)]
mod tests {
    use super::word_count;

    #[test]
    fn counts_three_words() {
        assert_eq!(word_count("rust cargo test"), 3);
    }

    #[test]
    fn blank_is_zero() {
        assert_eq!(word_count(""), 0);
        assert_eq!(word_count(" \n\t "), 0);
    }

    #[test]
    fn splits_on_any_whitespace() {
        assert_eq!(word_count("a\nb\tc"), 3);
    }
}
