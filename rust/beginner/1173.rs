use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let start: i32 = input.trim().parse().unwrap();
    let mut vec: Vec<i32> = Vec::new();
    for i in 0..10 {
        if i == 0 { vec.push(start); continue; }
        vec.push(vec[i-1] * 2);
    }
    for i in 0..10 { println!("N[{}] = {}", i, vec[i]); }
}