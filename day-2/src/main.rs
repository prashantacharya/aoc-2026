use std::collections::HashMap;
use std::env;
use std::fs;

const ORDER: &str = "roygbv";

fn p1(input: &str) -> i32 {
    let mut distance: i32 = if input.starts_with('r') {
        6
    } else {
        ORDER.find(input.chars().next().unwrap()).unwrap() as i32
    };

    for i in 1..input.len() {
        let prev_idx = ORDER.find(input.chars().nth(i - 1).unwrap()).unwrap() as i32;
        let curr_idx = ORDER.find(input.chars().nth(i).unwrap()).unwrap() as i32;

        if prev_idx == curr_idx {
            distance += ORDER.len() as i32;
        } else if prev_idx < curr_idx {
            distance += curr_idx - prev_idx;
        } else {
            distance += 6 - prev_idx + curr_idx;
        }
    }

    distance
}

fn p2(input: &str) -> i32 {
    let mut max_ord = ORDER.to_string();
    let first = max_ord.remove(0);
    max_ord.push(first);

    let mut counts = HashMap::new();

    for ch in input.chars() {
        *counts.entry(ch).or_insert(0) += 1;
    }

    let mut rearranged_input = String::new();
    for i in (0..max_ord.len()).rev() {
        let key = max_ord.chars().nth(i).unwrap();
        let value = counts.get(&key).copied().unwrap_or(0);

        rearranged_input.push_str(&key.to_string().repeat(value as usize));
    }

    p1(&rearranged_input)
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file_name = if args.len() > 1 {
        args[1].clone()
    } else {
        "input".to_string()
    };

    let input = fs::read_to_string(file_name).unwrap();
    let input = input.trim().to_string();

    println!("PART 1");
    println!("{}", p1(&input));
    println!("PART 2");
    println!("{}", p2(&input));
}
