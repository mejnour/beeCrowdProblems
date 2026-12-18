use std::io;

fn main() {
    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("input failed");
    let tests: i32 = input.trim().parse().unwrap();

    for _ in 0..tests {
        let mut range_input = String::new();
        io::stdin().read_line(&mut range_input).expect("range_input failed");
        let mut iter = range_input.split_whitespace();

        let mut start: i32 = iter.next().unwrap().parse().unwrap();
        let mut elem_qtd: i32 = iter.next().unwrap().parse().unwrap();
        
        let mut result: i32 = 0;
        loop {
            if elem_qtd == 0 { break; }
            if start % 2 != 0 {
                result += start;
                start += 2;
                elem_qtd -= 1;
            } else {
                start += 1;
            };
        }
        println!("{}", result);
    }
}