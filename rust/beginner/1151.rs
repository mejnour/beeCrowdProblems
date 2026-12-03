use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let elements: i32 = input.trim().parse().unwrap();

    let mut start: i32 = 0;
    let mut actual: i32 = 1;

    if elements == 1 { println!("0"); return; }
    // if elements == 2 { println!("0 1"); return; }
    // if elements == 3 { println!("0 1 1"); return; }
    
    print!("0 1");
    for _ in 2..elements {
        let aux: i32 = actual;
        actual = actual + start;
        print!(" {}", actual);
        start = aux;
    }
    println!();
}