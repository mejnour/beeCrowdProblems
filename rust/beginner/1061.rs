use std::io::{self, Read};

fn main() {
    let mut entrada = String::new();
    io::stdin().read_to_string(&mut entrada).unwrap();

    let numeros: Vec<i64> = entrada
        .split_whitespace()
        .filter_map(|token| token.parse().ok())
        .collect();

    let (d1, h1, m1, s1) = (numeros[0], numeros[1], numeros[2], numeros[3]);
    let (d2, h2, m2, s2) = (numeros[4], numeros[5], numeros[6], numeros[7]);

    let inicio = total_segundos(d1, h1, m1, s1);
    let fim = total_segundos(d2, h2, m2, s2);
    let total = fim - inicio;

    let dias = total / 86_400;
    let horas = (total % 86_400) / 3_600;
    let minutos = (total % 3_600) / 60;
    let segundos = total % 60;

    println!("{} dia(s)", dias);
    println!("{} hora(s)", horas);
    println!("{} minuto(s)", minutos);
    println!("{} segundo(s)", segundos);
}

fn total_segundos(dia: i64, hora: i64, minuto: i64, segundo: i64) -> i64 {
    dia * 86_400 + hora * 3_600 + minuto * 60 + segundo
}