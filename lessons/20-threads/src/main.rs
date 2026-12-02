use std::sync::mpsc;
use std::thread;

fn main() {
    println!("=== 这个特性在干什么 ===");
    println!("std::thread::spawn 启动的是操作系统线程，可以在多个核上同时跑。");
    println!("下面两个线程各自把一组数加总，再用 mpsc 通道把结果送回主线程；主线程 join 之后打印部分和与总和。");
    println!("借用检查器不允许在没有 Mutex、Arc 这类同步原语时，把可变状态共享给多个线程，所以这个例子里没有数据竞争。");

    println!("=== Python 里有没有同等的东西 ===");
    println!("对应 Python 的 threading，加上 queue.Queue 把数传回主线程。");
    println!("Python 线程受 GIL 限制，CPU 密集时常常改用 multiprocessing；Rust 的线程没有 GIL，未同步的可变共享会在编译期被拦住。");

    println!("=== 跑起来看 ===");
    // Python:
    // q = queue.Queue()
    // threading.Thread(target=lambda: q.put(sum([1, 2, 3, 4]))).start()
    // threading.Thread(target=lambda: q.put(sum([5, 6, 7]))).start()
    // print(q.get() + q.get())
    // 每个线程只拥有自己的 Sender，没有把同一份可变数据借给两个线程，所以不需要 Mutex。
    let (tx, rx) = mpsc::channel();
    let tx_b = tx.clone();

    let handle_a = thread::spawn(move || {
        let sum: i32 = [1, 2, 3, 4].into_iter().sum();
        tx.send(("A", sum)).expect("发送失败");
    });
    let handle_b = thread::spawn(move || {
        let sum: i32 = [5, 6, 7].into_iter().sum();
        tx_b.send(("B", sum)).expect("发送失败");
    });

    handle_a.join().expect("线程 A 中断");
    handle_b.join().expect("线程 B 中断");

    let first = rx.recv().expect("通道里没有数据");
    let second = rx.recv().expect("通道里没有数据");
    let (sum_a, sum_b) = if first.0 == "A" {
        (first.1, second.1)
    } else {
        (second.1, first.1)
    };
    println!("线程 A 的和: {sum_a}");
    println!("线程 B 的和: {sum_b}");
    println!("两个线程的总和: {}", sum_a + sum_b);
}
