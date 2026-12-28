use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let tests: u32 = input.trim().parse().unwrap();

    for _ in 1..=tests {
        let mut inputb = String::new();
        io::stdin().read_line(&mut inputb).expect("inputb failed");
        let mut iter = inputb.split_whitespace();

        let pa: u32 = iter.next().unwrap().parse().unwrap();
        let pb: u32 = iter.next().unwrap().parse().unwrap();
        let ga: f64 = iter.next().unwrap().parse().unwrap();
        let gb: f64 = iter.next().unwrap().parse().unwrap();

        calc_time(pa, pb, ga, gb);
    }
}

fn calc_time(mut pa: u32, mut pb: u32, ga: f64, gb: f64) {
    let mut years: u32 = 0;
    loop {
        if years > 100 { break; }
        if pa > pb { break; }
        pa = crescer(pa, ga);
        pb = crescer(pb, gb);
        years += 1;
    }
    if years <= 100 {
        println!("{} anos.", years);
    } else {
        println!("Mais de 1 seculo.");
    }
}

fn crescer(pop: u32, taxa: f64) -> u32 {
    (pop as f64 * (1.0 + taxa / 100.0)) as u32
}
