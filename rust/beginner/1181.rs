use std::io;

fn main() {
    let mut input_a = String::new();
    io::stdin().read_line(&mut input_a).expect("input_a failed");
    let row: usize = input_a.trim().parse().unwrap();

    let mut input_b = String::new();
    io::stdin().read_line(&mut input_b).expect("input_b failed");
    let op: char = input_b.trim().parse().unwrap();

    let mut matrix: [[f64; 12]; 12] = [[0.0; 12]; 12];
    for i in 0..12 {
        for j in 0..12 {
            let mut input_c = String::new();
            io::stdin().read_line(&mut input_c).expect("input_c failed");
            matrix[i][j] = input_c.trim().parse().unwrap();
        }
    }

    let mut result: f64 = matrix[row].iter().sum();

    if op == 'M' { result = result / 12.0; }

    println!("{:.1}", result);
}