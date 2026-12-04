use itertools::Itertools;
use std::{
    collections::{HashMap, HashSet},
    fs::File,
    io::{BufRead, BufReader},
    path::Component::ParentDir,
};

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);

    // Find all pairs of trees on each line and note their row.
    let mut pairs: HashMap<[usize; 2], Vec<usize>> = HashMap::new();
    for (row, line) in reader.lines().enumerate() {
        let Ok(line) = line else { continue };
        let indices: Vec<_> = line
            .bytes()
            .enumerate()
            .filter_map(|(i, b)| if b == b'#' { Some(i) } else { None })
            .collect();
        for pair in indices.iter().map(|idx| *idx).array_combinations::<2>() {
            pairs
                .entry(pair)
                .and_modify(|rows| rows.push(row))
                .or_insert(Vec::from([row]));
        }
    }
    // Count how many valid squares I have by checking the distance between two pairs.
    let mut sum: usize = 0;
    for (pair, rows) in pairs {
        for [l, r] in rows.iter().map(|x| *x).array_combinations() {
            if r - l == pair[1] - pair[0] {
                sum += 1;
            }
        }
    }
    println!("Number of squares found: {}", sum);
    Ok(())
}

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Default, Hash)]
struct Vector {
    x: i32,
    y: i32,
}

impl Vector {
    fn new(x: i32, y: i32) -> Self {
        Vector { x, y }
    }

    fn add(&self, other: &Self) -> Self {
        Vector {
            x: self.x + other.x,
            y: self.y + other.y,
        }
    }

    fn sub(&self, other: &Self) -> Self {
        Vector {
            x: self.x - other.x,
            y: self.y - other.y,
        }
    }
    fn perpendicular(&self) -> Self {
        Vector {
            x: -self.y,
            y: self.x,
        }
    }
}

fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut trees: HashSet<Vector> = HashSet::new();
    for (row, line) in reader.lines().enumerate() {
        let Ok(line) = line else { continue };
        for col in line
            .bytes()
            .enumerate()
            .filter_map(|(i, b)| if b == b'#' { Some(i) } else { None })
        {
            trees.insert(Vector::new(row as i32, col as i32));
        }
    }
    let mut sum = 0;
    for mut pair in trees.iter().array_combinations::<2>() {
        pair.sort();
        let [tree1, tree2] = pair;
        if tree1.y >= tree2.y {
            continue;
        }
        let perpendicular = tree2.sub(tree1).perpendicular();
        if trees.contains(&tree1.add(&perpendicular)) && trees.contains(&tree2.add(&perpendicular))
        {
            sum += 1;
        }
    }
    println!("Number of squares (with rotated) found: {}", sum);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "./src/input.txt";
    part1(input)?;
    part2(input)?;
    Ok(())
}
