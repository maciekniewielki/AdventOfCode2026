use std::{fs, println};

fn part1(cases: &Vec<String>) -> usize {
    return cases.iter().map(get_fewest_instructions).sum();
}

fn part2(cases: &Vec<String>) -> usize {
    return get_fewest_instructions(&cases.join(""));
}

fn get_fewest_instructions(barcode: &String) -> usize {
    let illegibles = barcode.chars().filter(|c| *c == '?').count();
    if illegibles >= barcode.len() - 1 {
        // Trivial solution when there is at most one non-? character
        return 1;
    }

    for size in 1..barcode.len() {
        if can_generate_instruction(barcode, size) {
            return size;
        }
    }

    return barcode.len();
}

fn can_generate_instruction(barcode: &String, length: usize) -> bool {
    let codes = barcode.char_indices().filter(|(_, c)| *c != '?');

    let mut instruction = vec!['?'; length];
    for code in codes {
        let target_index = code.0 % length;
        let target_value = code.1;

        let existing_value = instruction[target_index];
        if existing_value != '?' && existing_value != target_value {
            // We'd have to place another code on top of an existing one
            return false;
        }

        instruction[target_index] = target_value;
    }

    return true;
}

fn parse(input: &str) -> Vec<String> {
    return input.lines().map(|line| String::from(line)).collect();
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("input.txt file exists");
    let cases = parse(&input);
    let p1 = part1(&cases);
    let p2 = part2(&cases);
    println!("{p1}\n{p2}");
}
