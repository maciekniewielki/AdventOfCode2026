use itertools::Itertools;
use regex::Regex;
use std::{cmp, collections::HashSet, fs, println};

enum ButtonAction {
    Append(String),
    Multiply(String),
    Divide(String),
    Map(String, String),
    Oct(),
    Bksp(),
    None(),
}

fn part1(actions: &Vec<ButtonAction>) -> u64 {
    let actions_of_actions = vec![actions; 3];
    let cases = actions_of_actions
        .iter()
        .map(|x| x.iter())
        .multi_cartesian_product();

    let mut counter: HashSet<u64> = HashSet::new();
    for presses in cases {
        let mut state = String::from("0");
        for press in presses {
            state = apply_button(&state, press);
        }
        counter.insert(state.parse().unwrap_or_default());
    }
    return counter.iter().sum();
}

fn part2(_cases: &Vec<ButtonAction>) -> usize {
    return 0;
}

fn apply_button(val: &String, action: &ButtonAction) -> String {
    let result = match action {
        ButtonAction::Append(what) => format!("{val}{what}"),
        ButtonAction::Multiply(what) => format!(
            "{0}",
            val.parse::<u64>().unwrap_or_default()
                * what.parse::<u64>().expect("Value is an integer")
        ),
        ButtonAction::Divide(by_what) => format!(
            "{0}",
            val.parse::<u64>().unwrap_or_default()
                / by_what.parse::<u64>().expect("Value is an integer")
        ),
        ButtonAction::Map(from_what, to_what) => val.replace(from_what, &to_what),
        ButtonAction::Oct() => format!("{:o}", val.parse::<u64>().expect("Value is an integer")),
        ButtonAction::Bksp() => val
            .chars()
            .take(cmp::max(val.len() - 1, 0))
            .collect::<String>(),
        ButtonAction::None() => val.clone(),
    };
    if result.is_empty() || result == "0" {
        return String::from("0");
    }
    return result.trim_start_matches('0').to_string();
}

fn parse(input: &str) -> Vec<ButtonAction> {
    let re = Regex::new(r"\[(.*?)\]").unwrap();
    return re
        .find_iter(input)
        .map(|capture| {
            let s = capture.as_str();
            parse_action(&s)
        })
        .collect();
}

fn parse_action(action: &str) -> ButtonAction {
    if action == "[oct]" {
        return ButtonAction::Oct();
    }
    if action == "[bksp]" {
        return ButtonAction::Bksp();
    }
    if action.contains("->") {
        let re = Regex::new(r"\d+").unwrap();
        let nums: Vec<String> = re
            .find_iter(action)
            .map(|m| m.as_str().to_owned())
            .take(2)
            .collect();
        return ButtonAction::Map(nums[0].clone(), nums[1].clone());
    }
    if action.contains("/") {
        let re = Regex::new(r"\d+").unwrap();
        let num: String = re
            .find(action)
            .map(|m| m.as_str().to_owned())
            .expect("Diving number to exist");
        return ButtonAction::Divide(num);
    }
    if action.contains("*") {
        let re = Regex::new(r"\d+").unwrap();
        let num: String = re
            .find(action)
            .map(|m| m.as_str().to_owned())
            .expect("Multiplying number to exist");
        return ButtonAction::Multiply(num);
    }

    let re = Regex::new(r"\d+").unwrap();
    let num: String = re
        .find(action)
        .map(|m| m.as_str().to_owned())
        .expect("Appending number to exist");
    return ButtonAction::Append(num);
}

fn main() {
    let input = fs::read_to_string("input.txt").expect("input.txt file exists");
    let mut cases = parse(&input);
    cases.push(ButtonAction::None());
    let p1 = part1(&cases);
    let p2 = part2(&cases);
    println!("{p1}\n{p2}");
}
