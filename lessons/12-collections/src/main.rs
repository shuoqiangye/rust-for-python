use std::collections::HashMap;

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("Vec<T> 是可增长的连续数组，push 在末尾追加元素，下标运算读取你确定存在的那一项。");
    println!("get 也按下标取值，但返回 Option，越界时得到 None，而不是立刻 panic。");
    println!("HashMap<K, V> 按键存放值：insert 写入或覆盖，entry 在“已有就修改、没有就插入”时只查找一次。");
    println!();
    println!("=== Python 里有没有同等的东西 ===");
    println!("list 对应 Vec，dict 对应 HashMap，用下标和键取值的写法很像。");
    println!("Python 里 list 越界抛出 IndexError，dict 缺键抛出 KeyError；dict.get 更接近这里的 get，找不到时返回 None。");
    println!("没有与 entry 一一对应的操作，通常要先判断键在不在，再分别赋值。");
    println!();
    println!("=== 跑起来看 ===");

    let mut nums = vec![10, 20, 30];
    nums.push(40);
    println!("push 之后用下标读取 nums[0] = {}", nums[0]);
    println!("get(1) 返回 {:?}", nums.get(1));
    println!("get(9) 越界返回 {:?}", nums.get(9));

    let mut scores = HashMap::new();
    scores.insert("小红", 95);
    scores.insert("小明", 90);
    let ming = scores
        .entry("小明")
        .and_modify(|s| *s += 5)
        .or_insert(0);
    println!("entry 修改已有的小明：{ming}");
    let gang = scores.entry("小刚").or_insert(80);
    println!("entry 插入没有的小刚：{gang}");
    println!("get 缺少的键：{:?}", scores.get("小李"));
}
