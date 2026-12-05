use std::collections::{HashMap, HashSet};
use std::time::Instant;

const _EXAMPLE: &str = r"[9] [*9] [/2] [1->9] [oct] [bksp]";

const INPUT: &str = r"[*7] [*9] [bksp] [0->9] [/3] [1->9] [oct] [3] [5]";

fn main() {
    let start = Instant::now();
    let result = day5_1(INPUT);
    println!("Result 1: {} in {:?}", result, start.elapsed());

    let start = Instant::now();
    let result = day5_2(INPUT);
    println!("Result 2: {} in {:?}", result, start.elapsed());
}

fn day5_1(input: &str) -> u32 {
    let commands = parse_commands(input);
    let mut cache = HashMap::new();

    let mut results = next(0, 3, &commands, &mut cache);
    results.sort_unstable();
    results.dedup();
    results.iter().sum()
}

fn day5_2(input: &str) -> u32 {
    let commands = parse_commands(input);
    let mut cache = HashMap::new();

    fill_cache(&commands, &mut cache);
    let mut result: HashSet<u32> = HashSet::from_iter(cache.into_values());
    result.drain().sum()
}

fn parse_commands(input: &str) -> Vec<Command> {
    let buttons = input.split(' ').collect::<Vec<_>>();
    buttons
        .into_iter()
        .flat_map(|button| {
            let command = button.trim_start_matches('[').trim_end_matches(']');
            if command == "bksp" {
                Some(Command::Backspace)
            } else if command == "oct" {
                Some(Command::Octal)
            } else if command.chars().all(|c| c.is_numeric()) {
                let v = command.parse::<u32>().unwrap();
                Some(Command::Append(v))
            } else if command.starts_with("*") {
                let v = command[1..].parse::<u32>().unwrap();
                Some(Command::Mul(v))
            } else if command.starts_with("/") {
                let v = command[1..].parse::<u32>().unwrap();
                Some(Command::Div(v))
            } else if let Some((a, b)) = command.split_once("->") {
                Some(Command::Map((
                    a.chars().nth(0).unwrap().to_digit(10).unwrap(),
                    b.chars().nth(0).unwrap().to_digit(10).unwrap(),
                )))
            } else {
                None
            }
        })
        .collect()
}

#[derive(Debug, Hash, Eq, PartialEq, Copy, Clone)]
enum Command {
    Append(u32),
    Backspace,
    Octal,
    Mul(u32),
    Div(u32),
    Map((u32, u32)),
}

impl Command {
    fn call(&self, n: u32) -> u32 {
        let v = match self {
            Self::Append(v) => n * 10 + v,
            Self::Backspace => n / 10,
            Self::Octal => to_octal(n),
            Self::Div(v) => n / v,
            Self::Mul(v) => n * v,
            Self::Map((a, b)) => replace_digits(n, *a, *b),
        };
        if v >= 10000 { n } else { v }
    }
}

fn to_octal(mut n: u32) -> u32 {
    let mut result = 0;
    let mut factor = 1;
    while n > 0 {
        let x = n % 8;
        result += x * factor;
        n /= 8;
        factor *= 10;
    }
    result
}

fn replace_digits(mut n: u32, from: u32, to: u32) -> u32 {
    let mut result = n;
    let mut factor = 1;
    loop {
        if n % 10 == from {
            result = result - from * factor + to * factor;
        }
        n /= 10;
        if n == 0 {
            break;
        }
        factor *= 10;
    }
    result
}

fn fill_cache(commands: &[Command], cache: &mut HashMap<(Command, u32), u32>) {
    let mut values: HashSet<u32> = HashSet::from_iter([0]);
    while !values.is_empty() {
        for value in values.drain().collect::<Vec<_>>() {
            for command in commands {
                if !cache.contains_key(&(*command, value)) {
                    let v = command.call(value);
                    cache.insert((*command, value), v);
                    values.insert(v);
                }
            }
        }
    }
}

fn next(
    n: u32,
    level: u32,
    commands: &[Command],
    cache: &mut HashMap<(Command, u32), u32>,
) -> Vec<u32> {
    if level == 0 {
        return vec![n];
    }
    commands
        .iter()
        .flat_map(|b| next(press(*b, n, cache), level - 1, commands, cache))
        .collect()
}

fn press(command: Command, display: u32, cache: &mut HashMap<(Command, u32), u32>) -> u32 {
    if let Some(v) = cache.get(&(command, display)) {
        *v
    } else {
        let v = command.call(display);
        cache.insert((command, display), v);
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn day5_1_example() {
        let result = day5_1(_EXAMPLE);
        assert_eq!(result, 4268);
    }
    #[test]
    fn day5_1_test() {
        let result = day5_1(INPUT);
        assert_eq!(result, 22560);
    }

    #[test]
    fn day5_2_example() {
        let result = day5_2(_EXAMPLE);
        assert_eq!(result, 35332647);
    }
    #[test]
    fn day5_2_test() {
        let result = day5_2(INPUT);
        assert_eq!(result, 38494475);
    }
}
