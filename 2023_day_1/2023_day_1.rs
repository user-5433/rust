use std::fs::File;
use std::io::{BufRead, BufReader, Result};

fn get_number(line: &str) -> i32 {
    let mut first_digit: Option<char> = None;
    let mut last_digit: Option<char> = None;

    for c in line.chars() {
        if c >= '0' && c <= '9' {
            first_digit = Some(c);
            break;
        }
    }

    for c in line.chars().rev() {
        if c >= '0' && c <= '9' {
            last_digit = Some(c);
            break;
        }
    }

    match (first_digit, last_digit) {
        (Some(f), Some(l)) => {
            let mut s = String::new();
            s.push(f);
            s.push(l);
            s.parse::<i32>().unwrap_or(0)
        }
        _ => 0,
    }
}

fn sum() -> Result<i32> {
    let file = File::open("data.txt")?;
    let reader = BufReader::new(file);
    let mut total = 0;

    for line in reader.lines() {
        let line = line?;
        println!("{line}");
        total += get_number(&line);
    }

    Ok(total)
}

fn main() {
    match sum() {
        Ok(result) => println!("{}", result),
        Err(e) => eprintln!("Error: {}", e),
    }
}