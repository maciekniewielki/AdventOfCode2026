use std::fs;

fn part1(destinations: Vec<char>) -> i64 {
    return count_steps(destinations);
}

fn part2(mut destinations: Vec<char>) -> i64 {
    destinations.sort_by(|a, b| (get_order(*b)).cmp(&get_order(*a)));
    return count_steps(destinations);
}

fn count_steps(destinations: Vec<char>) -> i64 {
    let mut current = 'r';
    let mut total = 0;
    for d in destinations {
        total += get_steps(current, d);
        current = d;
    }
    return total;
}

fn get_steps(from: char, to: char) -> i64 {
    let diff = get_order(to) - get_order(from);
    return if diff > 0 { diff } else { diff + 6 };
}

fn get_order(c: char) -> i64 {
    return match c {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => 9999999,
    };
}

fn parse(input: &str) -> Vec<char> {
    return input.chars().collect();
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("input.txt file exists");
    let destinations = parse(&input);
    let p1 = part1(destinations.clone());
    let p2 = part2(destinations.clone());
    println!("{p1}\n{p2}");
}
