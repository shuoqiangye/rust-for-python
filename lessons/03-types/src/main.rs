fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("每个值在编译期就有固定类型。这里用到整数 i32、浮点 f64、布尔 bool，以及单个 Unicode 字符 char。");
    println!("类型经常可以省略，编译器会推断：整数默认是 i32，小数默认是 f64。");
    println!("不同的数字类型不会自动互相转换。要把 i32 和 f64 放在一起算，必须用 as 写明转换。");
    println!("char 用单引号，表示一个字符；字符串用双引号，是另一种类型，不能隐式互换。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("Python 有 int、float 和 bool，但那是运行时对象的类型。名字本身不固定，下一行可以绑到别的类型上。");
    println!("1 + 1.5 在 Python 里会自动把 int 提升成 float；Rust 不允许这种隐式数字转换。");
    println!("Python 也没有单独的 char，一个字只是长度为 1 的 str。Rust 把单个字符和字符串分成两种类型。");

    println!("=== 跑起来看 ===");
    // Python: n = 7  运行时才知道是 int
    let n: i32 = 7;
    // 不写类型也能推断。整数默认 i32，小数默认 f64
    let guessed = 3;
    let pi = 3.14;
    println!("整数 {}，推断的整数 {}，推断的浮点 {}", n, guessed, pi);

    // Python: print(1 + 1.5)  可以直接算
    // Rust: i32 和 f64 不能直接相加，先把整数显式转成 f64
    let whole: i32 = 1;
    let real: f64 = 1.5;
    let sum = whole as f64 + real;
    println!("显式转换后相加：{}", sum);

    let flag: bool = false;
    println!("布尔：{}", flag);

    // Python: ch = "中"  仍然是 str，单引号双引号没有类型差别
    // Rust: '中' 是 char，"中" 是字符串
    let ch: char = '中';
    let text: &str = "中";
    println!("单个字符 char：'{}'，字符串：\"{}\"", ch, text);
}
