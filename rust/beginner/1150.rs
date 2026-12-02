use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("failed input");
    let start: i32 = input.trim().parse().unwrap();

    let mut acc: i32 = 0;
    loop {
        let mut input2 = String::new();
        io::stdin().read_line(&mut input2).expect("failed input2");
        let target: i32 = input2.trim().parse().unwrap();

        if target <= start { continue; }

        for i in start..=target {
            if acc > target { println!("acc: {}", acc); acc = i; break; }
            acc += i;
        }

        break;
    }

    println!("{}", acc - start);
}