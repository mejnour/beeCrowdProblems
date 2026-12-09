use std::io;

fn main() {
    let mut qtd: f64 = 0.0;
    let mut acc: f64 = 0.0;
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let age: i32 = input.trim().parse().unwrap();
        if age < 0 { break; }
        acc += age as f64;
        qtd += 1.0;
    }
    println!("{:.2}", acc / qtd);
}