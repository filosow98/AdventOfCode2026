use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap},
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(PartialEq, Eq, Debug)]
struct IDCount {
    id: usize,
    count: usize,
}

impl Ord for IDCount {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        other.count.cmp(&self.count)
    }
}

impl PartialOrd for IDCount {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let file = File::open("./src/input.txt")?;
    let reader = BufReader::new(file);
    let mut counter: HashMap<usize, usize> = HashMap::new();
    for line in reader.lines() {
        counter
            .entry(line?.parse::<usize>()?)
            .and_modify(|count| *count += 1)
            .or_insert(1);
    }
    let mut three_most_common: BinaryHeap<IDCount> = BinaryHeap::new();
    let mut three_least_common: BinaryHeap<Reverse<IDCount>> = BinaryHeap::new();
    counter.iter().for_each(|(&k, &v)| {
        three_most_common.push(IDCount { id: k, count: v });
        three_least_common.push(Reverse(IDCount { id: k, count: v }));
        if three_most_common.len() > 3 {
            three_most_common.pop();
        }
        if three_least_common.len() > 3 {
            three_least_common.pop();
        }
    });
    let most_common_product: usize = three_most_common.iter().map(|id| id.id).product();
    let least_common_product: usize = three_least_common.iter().map(|Reverse(id)| id.id).product();
    println!(
        "Product of the three most common IDs: {}",
        most_common_product
    );
    println!(
        "Product of the three least common IDs: {}",
        least_common_product
    );
    Ok(())
}
