use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let mut iter = input.split_whitespace();

    let mut vec: Vec<i32> = Vec::new();
    loop {
        let elem: i32 = iter.next().unwrap().parse().unwrap();
        if elem <= 0 { continue; }
        vec.push(elem);
        if vec.len() == 2 { break; }
    }

    let mut start: i32 = vec[0];
    let mut sum: i32 = 0;
    let mut acc: i32 = 1;
    loop {
        sum += start;
        start += 1;
        if acc == vec[1] { break; }
        acc += 1;
    };

    println!("{}", sum);
}