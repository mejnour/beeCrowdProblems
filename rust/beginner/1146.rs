use std::io;

fn main() {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let target: u32 = input.trim().parse().unwrap();
        if target == 0 { break; }

        for i in 1..=target {
            if i == target {
                println!("{}", i);
                break;
            }
            print!("{} ", i);
        }
    }
}