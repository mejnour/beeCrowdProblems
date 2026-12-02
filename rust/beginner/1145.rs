use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let mut iter = input.split_whitespace();

    let step: usize = iter.next().unwrap().parse().unwrap();
    let target: u32 = iter.next().unwrap().parse().unwrap();

    for i in (1..=target).step_by(step) {
        print!("{}", i);
        for j in i+1..=(i-1+step as u32) {
            if j > target { break; }
            print!(" {}", j);
        }
        println!("");
    }
}