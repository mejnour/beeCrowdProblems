use std::io;

fn main() {
    let mut vec: [f64; 100] = [0.0; 100];
    for i in 0..100 {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let elem: f64 = input.trim().parse().unwrap();
        vec[i] = elem;
    }
    for j in 0..100 { if vec[j] <= 10.0 { println!("A[{}] = {:.1}", j, vec[j]); }}
}