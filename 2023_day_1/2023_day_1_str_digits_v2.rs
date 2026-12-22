use std::fs::File;
use std::io::{BufRead, BufReader, Result};

fn find_digit(line: &str, index: usize) -> Option<i32> {
    let remaining = &line[index..];

    match remaining.chars().next()? {
        '1'..='9' => remaining.chars().next()?.to_digit(10).map(|d| d as i32),
        'o' if remaining.starts_with("one") => Some(1),
        't' if remaining.starts_with("two") => Some(2),
        't' if remaining.starts_with("three") => Some(3),
        'f' if remaining.starts_with("four") => Some(4),
        'f' if remaining.starts_with("five") => Some(5),
        's' if remaining.starts_with("six") => Some(6),
        's' if remaining.starts_with("seven") => Some(7),
        'e' if remaining.starts_with("eight") => Some(8),
        'n' if remaining.starts_with("nine") => Some(9),
        _ => None,
    }
}

fn get_number(line: &str) -> i32 {
    let mut first_digit: Option<i32> = None;
    let mut last_digit: Option<i32> = None;

    for (index, _) in line.char_indices() {
        if let Some(digit) = find_digit(line, index) {
            if first_digit.is_none() {
                first_digit = Some(digit);
            }

            last_digit = Some(digit);
        }
    }

    match (first_digit, last_digit) {
        (Some(first), Some(last)) => first * 10 + last,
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