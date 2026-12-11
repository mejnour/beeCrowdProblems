fn main() {
    let mut sum: f64 = 0.0;
    for i in 1..=100 {
        sum += 1.0/f64::from(i);
    }
    println!("{:.2}", sum);
}