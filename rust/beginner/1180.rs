use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let size: i32 = input.trim().parse().unwrap();

    let mut min: i32 = i32::MAX;
    let mut pos: i32 = 0;
    let mut multi_input = String::new();
    io::stdin().read_line(&mut multi_input).expect("multi_input failed");
    let mut iter = multi_input.split_whitespace();
    for i in 0..size {
        let elem: i32 = iter.next().unwrap().parse().unwrap();
        if elem < min { min = elem; pos = i; }
    }
    println!("Menor valor: {}", min);
    println!("Posicao: {}", pos);
}