use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let num_test: u32 = input.trim().parse().unwrap();

    for _ in 0..num_test {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let number: u32 = input.trim().parse().unwrap();

        if number == 0 || number == 1 {
            println!("Fib({}) = {}", number, number);
            continue;
        };

        let mut elem: u64 = 1;
        let mut elem_prev: u64 = 0;
        for _ in 2..=number {
            let aux: u64 = elem;
            elem = elem_prev + aux;
            elem_prev = aux;
        }
        println!("Fib({}) = {}", number, elem);
    }
}