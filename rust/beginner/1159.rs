use std::io;

fn main() {
    loop {
        let mut input = String::new();
        io::stdin().read_line(&mut input).expect("input failed");
        let mut start: i32 = input.trim().parse().unwrap();
        if start == 0 { break; }

        let mut elem_qtd: i32 = 5;
        let mut result: i32 = 0;
        loop {
            if elem_qtd == 0 { break; }
            if start % 2 == 0 {
                result += start;
                start += 2;
                elem_qtd -= 1;
            } else {
                start += 1;
            }
        }
        println!("{}", result);
    }
}