use std::fs::File;
use std::io::{BufRead, BufReader, Result};

use std::collections::HashMap;

fn get_number(line: &str) -> i32 {
    let mut first_digit: Option<i32> = None;
    let mut first_index: Option<usize> = None;
    let mut last_digit: Option<i32> = None;
    let mut last_index: Option<usize> = None;

    let string_to_digit: HashMap<&str, i32> = HashMap::from([
        ("one", 1), ("two", 2), ("three", 3),
        ("four", 4), ("five", 5), ("six", 6),
        ("seven", 7), ("eight", 8), ("nine", 9),
        ("1", 1), ("2", 2), ("3", 3),
        ("4", 4), ("5", 5), ("6", 6),
        ("7", 7), ("8", 8), ("9", 9),
    ]);

    for (s, digit) in &string_to_digit {
        let first = line.find(s);
        let last = line.rfind(s);

        if let Some(index) = first {
            if first_index.is_none() || index < first_index.unwrap() {
                first_index = Some(index);
                first_digit = Some(*digit);
            }
        }

        if let Some(index) = last {
            if last_index.is_none() || index > last_index.unwrap() {
                last_index = Some(index);
                last_digit = Some(*digit);
            }
        }
    }

    match (first_digit, last_digit) {
        (Some(first), Some(last)) => first * 10 + last,
        _ => 0,
    }
}

fn sum() -> Result<i32> {
    let file = File::open("data_2.txt")?;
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