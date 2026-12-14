use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let target: i32 = input.trim().parse().unwrap();

    for i in 1..=target {
        if target % i == 0 { println!("{}", i); }
    }
}