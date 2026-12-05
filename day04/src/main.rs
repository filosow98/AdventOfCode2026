use std::{
    fs::File,
    io::{BufRead, BufReader},
};

struct MatchPattern {
    barcode: Vec<u8>,
}

impl MatchPattern {
    fn new(barcode: Vec<u8>) -> Self {
        MatchPattern { barcode }
    }

    fn get_shortest_length(&self) -> usize {
        'lengths: for length in 1..=self.barcode.len() {
            let mut pattern = self.barcode[..length].to_owned();
            for chunk in self.barcode.chunks(length) {
                for (i, &c) in chunk.iter().enumerate() {
                    match (c, pattern[i]) {
                        (b'?', _) => continue,
                        (_, b'?') => {
                            pattern[i] = c;
                        }
                        _ => {
                            if pattern[i] != c {
                                continue 'lengths;
                            }
                        }
                    }
                }
            }
            return length;
        }
        unreachable!()
    }
}

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut sum = 0;
    for line in reader.lines().filter_map(|el| el.ok()) {
        sum += MatchPattern::new(line.into_bytes()).get_shortest_length();
    }
    println!("Sum of lengths of patterns found: {}", sum);
    Ok(())
}
fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut barcode = String::new();
    for line in reader.lines().filter_map(|el| el.ok()) {
        barcode.push_str(&line);
    }
    let length = MatchPattern::new(barcode.into_bytes()).get_shortest_length();
    println!("Shortest pattern length found: {}", length);
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "./src/input.txt";
    part1(input)?;
    part2(input)?;
    Ok(())
}
