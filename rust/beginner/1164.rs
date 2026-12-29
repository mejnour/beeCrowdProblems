use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let tests: u8 = input.trim().parse().unwrap();

    for _ in 0..tests {
        let mut input_number = String::new();
        io::stdin().read_line(&mut input_number).expect("input_number failed");
        let number: u32 = input_number.trim().parse().unwrap();
        
        let mut sum: u32 = 0;
        for i in 1..number {
            if number % i == 0 { sum += i; }
        }

        if sum == number { println!("{} eh perfeito", number); }
        else { println!("{} nao eh perfeito", number); }
    }
}