use aoc2026::{Words, input};
use regex::Regex;
use std::collections::{HashSet, VecDeque};
use std::sync::LazyLock;

static RE_PUSH: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[(?P<num>\d)\]").unwrap() });
static RE_MULT: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[\*(?P<num>\d)\]").unwrap() });
static RE_DIV: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[\/(?P<num>\d)\]").unwrap() });
static RE_REPL: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[(?P<num1>\d)\->(?P<num2>\d)\]").unwrap() });
static RE_OCT: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[oct\]").unwrap() });
static RE_BKSP: LazyLock<Regex> = LazyLock::new(|| { Regex::new(r"\[bksp\]").unwrap() });

fn main() {
    let inputs: Words<String> = input(5);
    let value = String::from("0");

    let solution1 = bfs(&value, 3, &inputs.0).iter().sum::<i32>();
    println!("Puzzle Part 1: {solution1}");

    let solution2 = bfs(&value, u32::MAX, &inputs.0).iter().sum::<i32>();
    println!("Puzzle Part 2: {solution2}");
}

fn bfs(start: &String, max_depth: u32, inputs: &[String]) -> HashSet<i32> {
    let mut set = HashSet::new();
    let mut queue = VecDeque::from([(start.clone(), 0)]);
    let mut seen = HashSet::from([key(start)]);

    while let Some((value, depth)) = queue.pop_front() {
        set.insert(value.parse::<i32>().unwrap());

        if depth >= max_depth {
            continue;
        }

        for word in inputs {
            let new_value = apply_code(&value, word);
            if seen.insert(key(&new_value)) {
                queue.push_back((new_value, depth + 1));
            }
        }
    }

    set
}

// Could be done better, but I couldn't care less
fn apply_code(value: &String, code: &String) -> String {
    let parse = |n: &str| n.parse::<i32>().unwrap(); 

    let new = match code {
        m if RE_PUSH.is_match(m) => { 
            let caps = RE_PUSH.captures(m).unwrap();
            format!("{value}{}", caps["num"].to_string())
        },
        m if RE_MULT.is_match(m) => {
            let caps = RE_MULT.captures(m).unwrap();
            (parse(value) * parse(&caps["num"])).to_string()
        },
        m if RE_DIV.is_match(m) => {
            let caps = RE_DIV.captures(m).unwrap();
            (parse(value) / parse(&caps["num"])).to_string()
        },
        m if RE_REPL.is_match(m) => {
            let caps = RE_REPL.captures(m).unwrap();
            value.replace(&caps["num1"], &caps["num2"])
        },
        m if RE_OCT.is_match(m) => {
            format!("{:o}", value.parse::<i32>().unwrap())
        },
        m if RE_BKSP.is_match(m) => {
            if value.len() == 1 {
                String::from("0")
            } else {
                value.get(..value.len()-1).unwrap().to_string()
            }
        },
        _ => String::from("0"),
    };

    if new.len() > 4 {
        value.to_string()
    } else {
        new
    }    
}

fn key(value: &str) -> u32 {
    format!("1{value}").parse().unwrap()
}
