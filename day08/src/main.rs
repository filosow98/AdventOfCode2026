fn part1(mut seed: String, start: usize, len: usize) {
    let mut i = 0;
    let mut copy_len = 1;

    while seed.len() < start + len {
        let chunk = seed[i..i + copy_len]
            .to_string()
            .chars()
            .rev()
            .collect::<String>();
        seed.extend(chunk.chars());
        i += 1;
        copy_len += 1;
    }
    println!("password: {}", &seed[(start - 1)..(start + len - 1)]);
}

fn get_character_index(seed: &str, position: usize) -> usize {
    // The index of the last character in the sequence is len(seed) + 1 + 2 + 3 + ... + n
    // or len(seed) + n(n + 1)/2 and the index of the source sequence is n.
    // I need to find n to know where the character was copied from.

    // Position starts at 1.
    assert!(position != 0);

    // If the position is in range, then return it.
    if position <= seed.len() {
        return position;
    }

    // Get approximate value of n by solving n^2 + n - 2*Sn = 0
    let n: f64 = ((-1.0 + (1.0 + 8.0 * position as f64).sqrt()) / 2.0).max(0.0);
    let mut n: usize = n as usize;

    // Adjust n so that the position is between S(n - 1) and Sn.
    while position > (n * (n + 1) / 2) + seed.len() {
        n += 1;
    }
    while position <= (n * (n - 1) / 2) + seed.len() {
        n -= 1;
    }

    // Last character index for the nth chunk.
    let last_in_chunk = (n * (n + 1) / 2) + seed.len();

    // Offset from the last character is the same as the offset from the first
    // character in the source sequence.
    let offset = last_in_chunk - position;
    let source = n + offset;

    // The new position can be beyond the seed so I call this funciton again
    // with the new position to lower it further.
    get_character_index(seed, source)
}

fn part2(seed: &str, start: usize, len: usize) {
    let mut result = String::new();
    for i in start..start + len {
        let pos = get_character_index(&seed, i);
        let c = seed.chars().nth(pos - 1).expect("get_character_index should return a character position that is within the size of the seed string.");
        result.push(c);
    }
    println!("{}", result);
}

fn main() {
    // my input
    let seed = "cwnfmhvt".to_string();
    let start = 1347;
    let len = 16;
    // test
    // let seed = "abcde".to_string();
    // let start = 60;
    // let len = 8;

    part1(seed.clone(), start, len);
    part2(&seed, start + 100_000_000_000_000, len);
}
