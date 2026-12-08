use std::io;

fn main() {
    let mut vec1: [i32; 20] = [0; 20];
    for i in (0..20).rev() {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let elem: i32 = input.trim().parse().unwrap();
        vec1[i] = elem;
    }

    for j in 0..20 { println!("N[{}] = {}", j, vec1[j]); }
}