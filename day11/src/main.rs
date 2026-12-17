use std::{
    fs::{File, read_to_string},
    io::{BufRead, BufReader},
};

fn part1(input: &str) {
    let file = File::open(input).unwrap();
    let reader = BufReader::new(file);
    let mut acc: i64 = 2026;
    for line in reader.lines().map(|l| l.unwrap()) {
        let words = line.split_whitespace().collect::<Vec<&str>>();
        match &words[..] {
            [_, _, "acc", _, num] => acc += num.parse::<i64>().unwrap(),
            [_, _, num, _, "acc"] => acc = num.parse::<i64>().unwrap() - acc,
            [_, _, "acc", _, num, _, _, ">", cond] => {
                if acc > cond.parse::<i64>().unwrap() {
                    acc += num.parse::<i64>().unwrap()
                }
            }
            [_, _, "acc", _, num, _, _, "<", cond] => {
                if acc < cond.parse::<i64>().unwrap() {
                    acc += num.parse::<i64>().unwrap()
                }
            }
            [_, _, num, _, "acc", _, _, ">", cond] => {
                if acc > cond.parse::<i64>().unwrap() {
                    acc = num.parse::<i64>().unwrap() - acc
                }
            }
            [_, _, num, _, "acc", _, _, "<", cond] => {
                if acc < cond.parse::<i64>().unwrap() {
                    acc = num.parse::<i64>().unwrap() - acc
                }
            }
            _ => panic!(),
        }
    }
    println!("acc = {}", acc);
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq)]
enum Condition {
    MoreThan(i64),
    LessThan(i64),
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq)]
struct MyRange {
    start: i64,
    end: i64,
}

impl MyRange {
    fn new(start: i64, end: i64) -> Self {
        Self { start, end }
    }
    fn merge(&self, other: &Self) -> Option<Self> {
        if self.end < other.start || self.start > other.end {
            None
        } else {
            Some(Self {
                start: self.start.min(other.start),
                end: self.end.max(other.end),
            })
        }
    }
    fn len(&self) -> i64 {
        self.end - self.start
    }

    fn neg(&self) -> Self {
        Self {
            start: -self.end + 1,
            end: -self.start + 1,
        }
    }

    fn contains(&self, num: i64) -> bool {
        if num >= self.start && num < self.end {
            return true;
        }
        return false;
    }

    fn add_num(&self, num: i64) -> Self {
        Self {
            start: self.start + num,
            end: self.end + num,
        }
    }

    fn add_if_result(&self, num: i64, cond: Condition) -> Vec<Self> {
        match cond {
            Condition::MoreThan(c) => {
                let mut res = Vec::new();
                let after_add = self.add_num(num);

                if self.contains(c) {
                    res.push(MyRange::new(self.start, c + 1));
                } else if self.end <= c {
                    res.push(self.clone());
                }
                if after_add.contains(c + 1) {
                    res.push(MyRange::new(c + 1, after_add.end));
                } else if after_add.start > c {
                    res.push(after_add);
                }
                return res;
            }
            Condition::LessThan(c) => {
                let mut res = Vec::new();
                let after_add = self.add_num(num);

                if self.contains(c) {
                    res.push(MyRange::new(c, self.end));
                } else if self.start >= c {
                    res.push(self.clone());
                }
                if after_add.contains(c - 1) {
                    res.push(MyRange::new(after_add.start, c));
                } else if after_add.end <= c {
                    res.push(after_add);
                }
                return res;
            }
        }
    }
    fn sub_if_result(&self, num: i64, cond: Condition) -> Vec<Self> {
        match cond {
            Condition::MoreThan(c) => {
                let mut res = Vec::new();
                let after_sub = self.neg().add_num(num);

                if self.contains(c) {
                    res.push(MyRange::new(self.start, c + 1));
                } else if self.end <= c {
                    res.push(self.clone());
                }
                if after_sub.contains(c + 1) {
                    res.push(MyRange::new(c + 1, after_sub.end));
                } else if after_sub.start > c {
                    res.push(after_sub);
                }
                return res;
            }
            Condition::LessThan(c) => {
                let mut res = Vec::new();
                let after_sub = self.neg().add_num(num);

                if self.contains(c) {
                    res.push(MyRange::new(c, self.end));
                } else if self.start >= c {
                    res.push(self.clone());
                }
                if after_sub.contains(c - 1) {
                    res.push(MyRange::new(after_sub.start, c));
                } else if after_sub.end <= c {
                    res.push(after_sub);
                }
                return res;
            }
        }
    }
}

fn part2(input: &str) {
    let content = read_to_string(input).unwrap();
    let mut accs: Vec<MyRange> = vec![MyRange::new(2026, 2027)];

    for line in content.lines().rev() {
        let words = line.split_whitespace().collect::<Vec<&str>>();
        let mut merged = vec![];
        let mut current = None;
        accs.sort_unstable();
        for acc in accs.drain(..) {
            if acc.len() == 0 {
                continue;
            }
            current = match current {
                None => Some(acc),
                Some(c) => match c.merge(&acc) {
                    Some(new_c) => Some(new_c),
                    None => {
                        merged.push(c);
                        Some(acc)
                    }
                },
            }
        }
        if let Some(c) = current {
            merged.push(c);
        }
        accs.extend_from_slice(&merged);

        match &words[..] {
            [_, _, "acc", _, num] => {
                for acc in &mut accs {
                    *acc = acc.add_num(-num.parse::<i64>().unwrap());
                }
            }
            [_, _, num, _, "acc"] => {
                for acc in &mut accs {
                    *acc = acc.neg().add_num(num.parse::<i64>().unwrap());
                }
            }
            [_, _, "acc", _, num, _, _, ">", cond] => {
                let mut new_accs = Vec::new();
                for acc in accs.drain(..) {
                    let num = num.parse::<i64>().unwrap();
                    new_accs.extend_from_slice(
                        &acc.add_if_result(-num, Condition::MoreThan(cond.parse().unwrap())),
                    );
                }
                accs.extend_from_slice(&new_accs);
            }
            [_, _, "acc", _, num, _, _, "<", cond] => {
                let mut new_accs = Vec::new();
                for acc in accs.drain(..) {
                    let num = num.parse::<i64>().unwrap();
                    new_accs.extend_from_slice(
                        &acc.add_if_result(-num, Condition::LessThan(cond.parse().unwrap())),
                    );
                }
                accs.extend_from_slice(&new_accs);
            }
            [_, _, num, _, "acc", _, _, ">", cond] => {
                let mut new_accs = Vec::new();
                for acc in accs.drain(..) {
                    let num = num.parse::<i64>().unwrap();
                    new_accs.extend_from_slice(
                        &acc.sub_if_result(num, Condition::MoreThan(cond.parse().unwrap())),
                    );
                }
                accs.extend_from_slice(&new_accs);
            }
            [_, _, num, _, "acc", _, _, "<", cond] => {
                let mut new_accs = Vec::new();
                for acc in accs.drain(..) {
                    let num = num.parse::<i64>().unwrap();
                    new_accs.extend_from_slice(
                        &acc.sub_if_result(num, Condition::LessThan(cond.parse().unwrap())),
                    );
                }
                accs.extend_from_slice(&new_accs);
            }
            _ => panic!(),
        }
    }
    let mut merged = vec![];
    let mut current = None;
    accs.sort_unstable();
    for acc in accs.drain(..) {
        if acc.len() == 0 {
            continue;
        }
        current = match current {
            None => Some(acc),
            Some(c) => match c.merge(&acc) {
                Some(new_c) => Some(new_c),
                None => {
                    merged.push(c);
                    Some(acc)
                }
            },
        }
    }
    if let Some(c) = current {
        merged.push(c);
    }
    accs.extend_from_slice(&merged);
    println!("acc len = {}", accs.iter().map(|r| r.len()).sum::<i64>());
}

fn main() {
    let input = "./src/input.txt";
    part1(input);
    part2(input);
}
