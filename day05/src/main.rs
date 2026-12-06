use regex::regex;
use std::{collections::HashSet, fmt::Write, fs::read_to_string};

#[derive(Debug, Clone)]
struct Microwave {
    timer: String,
    instructions_executed: usize,
}

#[derive(Debug, Clone, Copy)]
enum Instruction<'a> {
    Append(&'a str),
    Multiply(i32),
    Divide(i32),
    Replace(&'a str, &'a str),
    Octal,
    Bksp,
}

impl<'a> Instruction<'a> {
    fn from_str(s: &'a str) -> Self {
        if let Some(cap) = regex!(r"\[([0-9]+)\]").captures(s) {
            Instruction::Append(cap.get(1).unwrap().as_str())
        } else if let Some(cap) = regex!(r"\[\*([0-9]+)\]").captures(s) {
            Instruction::Multiply(cap[1].parse::<i32>().unwrap())
        } else if let Some(cap) = regex!(r"\[/([0-9]+)\]").captures(s) {
            Instruction::Divide(cap[1].parse::<i32>().unwrap())
        } else if let Some(cap) = regex!(r"\[([0-9]+)->([0-9]+)\]").captures(s) {
            Instruction::Replace(cap.get(1).unwrap().as_str(), cap.get(2).unwrap().as_str())
        } else if regex!(r"\[oct\]").is_match(s) {
            Instruction::Octal
        } else if regex!(r"\[bksp\]").is_match(s) {
            Instruction::Bksp
        } else {
            println!("{}", s);
            panic!()
        }
    }
}

impl Microwave {
    fn new() -> Self {
        Microwave {
            timer: String::from("0"),
            instructions_executed: 0,
        }
    }

    fn execute(&mut self, ins: Instruction) -> &Self {
        match ins {
            Instruction::Append(x) => self.append(x),
            Instruction::Multiply(x) => self.multiply(x),
            Instruction::Divide(x) => self.divide(x),
            Instruction::Replace(from, to) => self.replace(from, to),
            Instruction::Octal => self.octal(),
            Instruction::Bksp => self.bksp(),
        };
        self.instructions_executed += 1;
        self
    }

    fn append(&mut self, number: &str) -> &Self {
        match self.timer.as_str() {
            "0" => {
                self.timer.clear();
                self.timer.push_str(number);
            }
            _ => self.timer.push_str(number),
        }
        self
    }

    fn multiply(&mut self, number: i32) -> &Self {
        let value = self.timer.parse::<i32>().unwrap();
        self.timer.clear();
        let _ = write!(self.timer, "{}", number * value);
        self
    }
    fn divide(&mut self, number: i32) -> &Self {
        let value = self.timer.parse::<i32>().unwrap();
        self.timer.clear();
        let _ = write!(self.timer, "{}", value / number);
        self
    }

    fn replace(&mut self, from: &str, to: &str) -> &Self {
        self.timer = self.timer.replace(from, to);
        self
    }

    fn octal(&mut self) -> &Self {
        let value = self.timer.parse::<i32>().unwrap();
        self.timer.clear();
        let _ = write!(self.timer, "{:o}", value);
        self
    }

    fn bksp(&mut self) -> &Self {
        self.timer.pop();
        if self.timer.is_empty() {
            self.timer.push('0');
        }
        self
    }
}

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file_content = read_to_string(path)?;
    let instructions: Vec<_> = file_content
        .split_whitespace()
        .map(|s| Instruction::from_str(s))
        .collect();
    let mut results: HashSet<String> = HashSet::new();
    let microwave = Microwave::new();
    let mut stack = vec![microwave];
    while let Some(mic) = stack.pop() {
        results.insert(mic.timer.clone());
        if mic.instructions_executed == 3 {
            continue;
        }
        for ins in &instructions {
            let mut next_mic = mic.clone();
            next_mic.execute(*ins);
            stack.push(next_mic);
        }
    }
    let sum: i32 = results.iter().map(|s| s.parse::<i32>().unwrap()).sum();
    println!("Part1: Sum of unique results: {}", sum);
    Ok(())
}
fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file_content = read_to_string(path)?;
    let instructions: Vec<_> = file_content
        .split_whitespace()
        .map(|s| Instruction::from_str(s))
        .collect();
    let mut results: HashSet<String> = HashSet::new();
    let microwave = Microwave::new();
    let mut stack = vec![microwave];
    while let Some(mic) = stack.pop() {
        if mic.timer.len() > 4 || results.contains(&mic.timer) {
            continue;
        }
        results.insert(mic.timer.clone());

        for ins in &instructions {
            let mut next_mic = mic.clone();
            next_mic.execute(*ins);
            stack.push(next_mic);
        }
    }
    let sum: i32 = results.iter().map(|s| s.parse::<i32>().unwrap()).sum();
    println!("Part2: Sum of unique results: {}", sum);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "src/input.txt";
    part1(input)?;
    part2(input)?;
    Ok(())
}
