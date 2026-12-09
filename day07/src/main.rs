use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    ops::{Add, Div, Mul, Sub},
};

use regex::regex;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Position {
    At(i64, i64),
    From(i64, i64, String),
    Between(String, String),
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct Node {
    name: String,
    pos: Position,
}

impl Node {
    fn from_str(s: &str) -> Self {
        if let Some(cap) = regex!(r"([A-Z]+) is at ([0-9]+),([0-9]+)").captures(s) {
            return Node {
                name: cap.get(1).unwrap().as_str().to_owned(),
                pos: Position::At(
                    cap.get(2).unwrap().as_str().parse().unwrap(),
                    cap.get(3).unwrap().as_str().parse().unwrap(),
                ),
            };
        }
        if let Some(cap) =
            regex!(r"([A-Z]+) is ([+-][0-9]+),([+-][0-9]+) from ([A-Z]+)").captures(s)
        {
            return Node {
                name: cap.get(1).unwrap().as_str().to_owned(),
                pos: Position::From(
                    cap.get(2).unwrap().as_str().parse().unwrap(),
                    cap.get(3).unwrap().as_str().parse().unwrap(),
                    cap.get(4).unwrap().as_str().to_owned(),
                ),
            };
        }
        if let Some(cap) = regex!(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").captures(s) {
            return Node {
                name: cap.get(1).unwrap().as_str().to_owned(),
                pos: Position::Between(
                    cap.get(2).unwrap().as_str().to_owned(),
                    cap.get(3).unwrap().as_str().to_owned(),
                ),
            };
        }
        panic!()
    }
}

fn get_nodes(path: &str) -> HashMap<String, Vec<Node>> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let mut nodes = HashMap::new();
    for line in reader.lines().filter_map(|f| f.ok()) {
        let node = Node::from_str(&line);
        nodes
            .entry(node.name.clone())
            .and_modify(|v: &mut Vec<Node>| v.push(node.clone()))
            .or_insert(vec![node]);
    }
    nodes
}

#[derive(Debug)]
struct Nodes {
    nodes: HashMap<String, Vec<Node>>,
    known: HashMap<String, (i64, i64)>,
    visited: HashSet<String>,
}

impl Nodes {
    fn new(nodes: HashMap<String, Vec<Node>>) -> Self {
        Self {
            nodes,
            known: HashMap::new(),
            visited: HashSet::new(),
        }
    }

    fn get_pos(&mut self, name: &str) -> Option<(i64, i64)> {
        if self.known.contains_key(name) {
            return self.known.get(name).cloned();
        }
        if self.visited.contains(name) {
            return None;
        }
        self.visited.insert(name.to_owned());
        let Some(nodes) = self.nodes.get(name).cloned() else {
            return None;
        };
        for node in nodes {
            let Node { name, pos } = node;
            match &pos {
                Position::At(x, y) => {
                    let _ = self.known.insert(name.clone(), (*x, *y));
                    return Some((*x, *y));
                }
                Position::From(x, y, b) => {
                    if let Some(p) = self.get_pos(b) {
                        let res = (x + p.0, y + p.1);
                        self.known.insert(name.clone(), res);
                        return Some(res);
                    } else {
                        continue;
                    }
                }
                Position::Between(a, b) => {
                    if let Some(pa) = self.get_pos(a)
                        && let Some(pb) = self.get_pos(b)
                    {
                        let res = ((pa.0 + pb.0) / 2, (pa.1 + pb.1) / 2);
                        self.known.insert(name.clone(), res);
                        return Some(res);
                    } else {
                        continue;
                    }
                }
            }
        }
        None
    }
}
fn part1(path: &str) {
    let nodes = get_nodes(path);
    let mut nodes = Nodes::new(nodes);
    let shovel = nodes.get_pos("SHOVEL").expect("SHOVEL should be found.");
    println!("Shovel is at: {},{}", shovel.0, shovel.1);
}

// Part 2 - Gaussian Elimination

fn gcd(n: i64, m: i64) -> i64 {
    if m == 0 { n } else { gcd(m, n % m) }
}

#[derive(Debug, Clone, Copy)]
struct Frac {
    num: i64,
    den: i64,
}

impl Frac {
    fn new(num: i64, den: i64) -> Self {
        assert!(den != 0);
        Self { num, den }
    }
}

impl Add for Frac {
    type Output = Frac;

    fn add(self, rhs: Self) -> Self::Output {
        let mut num = self.num * rhs.den + (rhs.num * self.den);
        let mut den = self.den * rhs.den;
        if num == 0 {
            den = 1;
        } else {
            let div;
            if num > den {
                div = gcd(num.abs(), den.abs());
            } else {
                div = gcd(den.abs(), num.abs());
            }
            if div > 0 {
                num = num / div;
                den = den / div;
            }
        }
        Frac { num, den }
    }
}

impl Sub for Frac {
    type Output = Frac;

    fn sub(self, rhs: Self) -> Self::Output {
        let mut neg = rhs;
        neg.num = -neg.num;
        self + neg
    }
}

impl Div for Frac {
    type Output = Frac;

    fn div(self, rhs: Self) -> Self::Output {
        assert!(rhs.num != 0);
        let mut num = self.num * rhs.den;
        let mut den = self.den * rhs.num;
        if num == 0 {
            den = 1;
        } else {
            let div;
            if num > den {
                div = gcd(num.abs(), den.abs());
            } else {
                div = gcd(den.abs(), num.abs());
            }
            if div > 0 {
                num = num / div;
                den = den / div;
            }
        }

        Frac { num, den }
    }
}

impl Mul for Frac {
    type Output = Frac;

    fn mul(self, rhs: Self) -> Self::Output {
        let mut num = self.num * rhs.num;
        let mut den = self.den * rhs.den;
        if num == 0 {
            den = 1;
        } else {
            let div;
            if num > den {
                div = gcd(num.abs(), den.abs());
            } else {
                div = gcd(den.abs(), num.abs());
            }
            if div > 0 {
                num = num / div;
                den = den / div;
            }
        }
        Frac { num, den }
    }
}

fn get_just_nodes(path: &str) -> Vec<Node> {
    let file = File::open(path).unwrap();
    let reader = BufReader::new(file);
    let mut nodes = Vec::new();
    for line in reader.lines().filter_map(|f| f.ok()) {
        let node = Node::from_str(&line);
        nodes.push(node.clone());
    }
    nodes
}
#[derive(Debug)]
struct Matrix {
    fields: Vec<Frac>,
    width: usize,
    height: usize,
    keys: HashMap<String, usize>,
}

impl Matrix {
    fn new(nodes: Vec<Node>) -> Self {
        let height: usize = nodes.len();
        let mut keys = HashMap::new();
        let mut w = 0;
        for node in &nodes {
            if !keys.contains_key(&node.name) {
                keys.insert(node.name.clone(), w);
                w += 1;
            }
            let Node { name: _, pos } = node;
            match &pos {
                Position::At(_, _) => (),
                Position::From(_, _, a) => {
                    if !keys.contains_key(&a.clone()) {
                        keys.insert(a.clone(), w);
                        w += 1;
                    }
                }
                Position::Between(a, b) => {
                    if !keys.contains_key(&a.clone()) {
                        keys.insert(a.clone(), w);
                        w += 1;
                    }
                    if !keys.contains_key(&b.clone()) {
                        keys.insert(b.clone(), w);
                        w += 1;
                    }
                }
            }
        }
        let width = keys.len() + 2; // add columns for x and y position.
        let fields = vec![Frac::new(0, 1); width * height];
        let mut matrix = Matrix {
            fields,
            width,
            height,
            keys,
        };
        let mut h = 0;
        for node in &nodes {
            let Node { name, pos } = node;
            let i_name = matrix
                .keys
                .get(name)
                .cloned()
                .expect("Key should be inserted in the previous loop.");
            match &pos {
                Position::At(x, y) => {
                    matrix.set(i_name, h, Frac::new(1, 1));
                    matrix.set(matrix.width - 2, h, Frac::new(*x, 1));
                    matrix.set(matrix.width - 1, h, Frac::new(*y, 1));
                }
                Position::From(x, y, a) => {
                    let i_a = matrix
                        .keys
                        .get(a)
                        .cloned()
                        .expect("Key should be inserted in the previous loop.");

                    matrix.set(i_name, h, Frac::new(1, 1));
                    matrix.set(i_a, h, Frac::new(-1, 1));
                    matrix.set(matrix.width - 2, h, Frac::new(*x, 1));
                    matrix.set(matrix.width - 1, h, Frac::new(*y, 1));
                }
                Position::Between(a, b) => {
                    let i_a = matrix
                        .keys
                        .get(a)
                        .cloned()
                        .expect("Key should be inserted in the previous loop.");
                    let i_b = matrix
                        .keys
                        .get(b)
                        .cloned()
                        .expect("Key should be inserted in the previous loop.");

                    matrix.set(i_name, h, Frac::new(1, 1));
                    matrix.set(i_a, h, Frac::new(-1, 2));
                    matrix.set(i_b, h, Frac::new(-1, 2));
                    matrix.set(matrix.width - 2, h, Frac::new(0, 1));
                    matrix.set(matrix.width - 1, h, Frac::new(0, 1));
                }
            }
            h += 1;
        }
        matrix
    }

    fn get(&self, x: usize, y: usize) -> Frac {
        let idx = y * self.width + x;
        self.fields
            .get(idx)
            .expect("Indices are within the matrix.")
            .to_owned()
    }
    fn set(&mut self, x: usize, y: usize, frac: Frac) {
        let idx = y * self.width + x;
        self.fields[idx] = frac;
    }

    fn multiply_row(&mut self, row: usize, num: Frac) {
        let idx = row * self.width;
        for i in 0..self.width {
            self.fields[idx + i] = self.fields[idx + i] * num;
        }
    }
    fn subtract_multiplied_row(&mut self, row: usize, sub_row: usize, mult: Frac) {
        let idx = row * self.width;
        let sub_idx = sub_row * self.width;
        for i in 0..self.width {
            self.fields[idx + i] = self.fields[idx + i] - (self.fields[sub_idx + i] * mult);
        }
    }

    fn swap_rows(&mut self, row1: usize, row2: usize) {
        let idx1 = row1 * self.width;
        let idx2 = row2 * self.width;
        for i in 0..self.width {
            // println!("row1:{}, row2:{}", row1, row2);
            let temp = self.fields[idx1 + i];
            self.fields[idx1 + i] = self.fields[idx2 + i];
            self.fields[idx2 + i] = temp;
        }
    }

    fn first_nonzero_row(&self, col: usize, start: usize) -> Option<usize> {
        for i in start..self.height {
            if self.fields[i * self.width + col].num != 0 {
                return Some(i);
            };
        }
        None
    }

    fn gauss_elimination(&mut self) {
        let mut row_pivot = 0;
        for col in 0..(self.width - 2) {
            let Some(mut main_row) = self.first_nonzero_row(col, row_pivot) else {
                continue;
            };
            self.swap_rows(row_pivot, main_row);
            main_row = row_pivot;
            row_pivot += 1;
            let val = self.get(col, main_row);
            let reciprocal = Frac::new(1, 1) / val;
            self.multiply_row(main_row, reciprocal);
            for row in 0..self.height {
                if row == main_row {
                    continue;
                }
                let val = self.get(col, row);
                if val.num == 0 {
                    continue;
                }
                self.subtract_multiplied_row(row, main_row, val);
            }
        }
    }

    fn get_position(&self, name: &str) -> Option<(Frac, Frac)> {
        let Some(col) = self.keys.get(name) else {
            return None;
        };
        let Some(row) = self.first_nonzero_row(*col, 0) else {
            return None;
        };
        for i in 0..(self.width - 2) {
            // println!("{:?}", self.get(i, row));
            if i == *col {
                continue;
            };
            // assert!(self.get(i, row).num == 0)
        }
        let x = self.get(self.width - 2, row);
        let y = self.get(self.width - 1, row);
        Some((x, y))
    }
}

fn part2(path: &str) {
    let nodes = get_just_nodes(path);
    let mut matrix = Matrix::new(nodes);
    matrix.gauss_elimination();
    let x = matrix.get_position("X").expect("X should have a solution.");
    println!("X is at: {},{}", x.0.num / x.0.den, x.1.num / x.1.den);
}

fn main() {
    let input = "./src/input.txt";
    part1(input);
    part2(input);
}
