use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let num_test: u8 = input.trim().parse().unwrap();

    for _ in 0..num_test {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let number: u32 = input.trim().parse().unwrap();

        let mut sum: u32 = 0;
        for i in 1..=number {
            if number % i == 0 { sum += i; }
        }

        if sum == (number + 1) { println!("{} eh primo", number); }
        else { println!("{} nao eh primo", number); }
    }
}