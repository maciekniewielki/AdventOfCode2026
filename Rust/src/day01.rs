use std::{collections::HashMap, fs};

fn part1(data: &HashMap<u64, u64>) -> u64 {
    let mut count_vec: Vec<(u64, u64)> = data.iter().map(|(k, v)| (*k, *v)).collect();
    count_vec.sort_by(|a, b| b.1.cmp(&a.1));
    return mult_n_first(count_vec, 3);
}

fn part2(data: &HashMap<u64, u64>) -> u64 {
    let mut count_vec: Vec<(u64, u64)> = data.iter().map(|(k, v)| (*k, *v)).collect();
    count_vec.sort_by(|a, b| a.1.cmp(&b.1));
    return mult_n_first(count_vec, 3);
}

fn mult_n_first(vect: Vec<(u64, u64)>, n: usize) -> u64 {
    return vect
        .iter()
        .take(n)
        .map(|item| item.0)
        .reduce(|acc, e| acc * e)
        .unwrap_or(0);
}

fn parse(input: &str) -> HashMap<u64, u64> {
    let ids: Vec<u64> = input
        .lines()
        .map(|line| line.parse::<u64>().expect("Input is a number"))
        .collect();
    let mut count_map: HashMap<u64, u64> = HashMap::with_capacity(ids.len());
    for id in ids {
        *count_map.entry(id).or_default() += 1;
    }
    return count_map;
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("input.txt file exists");
    let data = parse(&input);
    let p1 = part1(&data);
    let p2 = part2(&data);
    println!("{p1}\n{p2}");
}
