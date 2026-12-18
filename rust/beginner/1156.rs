fn main() {
    let mut num: f64 = 1.0;
    let mut den: f64 = 1.0;
    let mut result: f64 = 0.0;
    loop {
        result += num / den;
        if num >= 39.0 { break; }
        num += 2.0;
        den *= 2.0;
    }
    println!("{:.2}", result);
}