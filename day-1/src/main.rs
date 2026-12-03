use std::collections::HashMap;
use std::env;
use std::fs;

fn count_k_least_frequent_elems(nums: &[u32], k: usize) -> Vec<u32> {
    let mut counts = HashMap::new();

    for &num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let max_count = counts.values().copied().max().unwrap_or(0);
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); max_count + 1];

    for (key, value) in &counts {
        buckets[*value].push(*key);
    }

    let mut result: Vec<u32> = Vec::with_capacity(k);

    for i in 0..=max_count {
        result.extend(&buckets[i]);

        if result.len() >= k {
            break;
        }
    }

    return result;
}

fn count_k_frequent_elems(nums: &[u32], k: usize) -> Vec<u32> {
    let mut counts = HashMap::new();

    for &num in nums {
        *counts.entry(num).or_insert(0) += 1;
    }

    let max_count = counts.values().copied().max().unwrap_or(0);
    let mut buckets: Vec<Vec<u32>> = vec![Vec::new(); max_count + 1];

    for (key, value) in &counts {
        buckets[*value].push(*key);
    }

    let mut result: Vec<u32> = Vec::with_capacity(k);

    for i in (0..=max_count).rev() {
        if buckets[i].len() > 0 {
            result.extend(&buckets[i]);
        }

        if result.len() >= k {
            break;
        }
    }

    return result;
}

fn p1(nums: &[u32]) {
    let top_3_elements = count_k_frequent_elems(nums, 3);

    let mut res: u128 = 1;

    for n in &top_3_elements {
        println!("{}", n)
    }

    for n in &top_3_elements {
        res *= *n as u128;
    }

    println!("{}", res);
}

fn p2(nums: &[u32]) {
    let least_3_freq_elements = count_k_least_frequent_elems(nums, 3);

    let mut res: u128 = 1;

    for n in &least_3_freq_elements {
        println!("{}", n)
    }

    for n in &least_3_freq_elements {
        res *= *n as u128;
    }

    println!("{}", res);
}

fn main() {
    let args: Vec<String> = env::args().collect();

    let file_name = if args.len() > 1 {
        args[1].clone()
    } else {
        "input".to_string()
    };

    let input = fs::read_to_string(file_name).unwrap();

    let numbers: Vec<u32> = input
        .lines()
        .map(|line| line.parse::<u32>().unwrap())
        .collect();

    println!("Part One:");
    p1(&numbers);

    println!("Part Two:");
    p2(&numbers);
}
