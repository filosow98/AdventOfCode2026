use std::{
    collections::HashMap,
    fs::File,
    io::{BufReader, Read},
};

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let map = HashMap::from([
        (b'r', 0),
        (b'o', 1),
        (b'y', 2),
        (b'g', 3),
        (b'b', 4),
        (b'v', 5),
    ]);
    let mut prev = 0;
    let mut diff;
    let mut sum = 0;
    for byte in reader.bytes() {
        let Some(this) = map.get(&byte?) else {
            break;
        };
        diff = this - prev;
        prev = *this;
        if diff < 1 {
            diff += 6;
        }
        sum += diff;
    }
    println!("The distance the robot traveled is: {}", sum);
    Ok(())
}
fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut counter: HashMap<u8, i32> = HashMap::new();
    for byte in reader.bytes() {
        let Ok(b) = byte else { break };
        counter.entry(b).and_modify(|v| *v += 1).or_insert(1);
    }
    let mut prev: u8 = 6;
    let mut sum = 0;
    for (color, this) in [
        (b'r', 6),
        (b'v', 5),
        (b'b', 4),
        (b'g', 3),
        (b'y', 2),
        (b'o', 1),
    ] {
        let Some(count) = counter.get(&color) else {
            continue;
        };
        sum += ((count - 1) * 6) + (this + 6 - prev) as i32;
        prev = this;
    }
    println!(
        "The distance the robot traveled with rearranged program is: {}",
        sum
    );
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "./src/input.txt";
    part1(input)?;
    part2(input)?;
    Ok(())
}
