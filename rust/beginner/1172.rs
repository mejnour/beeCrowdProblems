use std::io;

fn main() {
    let mut vec: Vec<i32> = Vec::new();
    for _ in 0..10 {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let mut elem = input.trim().parse().unwrap();
        if elem <= 0 { elem = 1; }
        vec.push(elem);
    }

    for i in 0..vec.len() { println!("X[{}] = {}", i, vec[i]); }
}