use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
};

struct Mainboard {
    data: Vec<u8>,
    width: i32,
    height: i32,
    trace_count: usize,
}

impl Mainboard {
    fn from_file(path: &str) -> Option<Self> {
        let file = File::open(path).ok()?;
        let reader = BufReader::new(file);
        let mut data = Vec::new();
        let mut width = 0;
        let mut height = 0;
        for line in reader.lines().filter_map(|l| l.ok()) {
            width = line.len() as i32;
            height += 1;
            data.extend_from_slice(line.as_bytes());
        }
        let trace_count = data.iter().filter(|&c| *c != b'#').count();
        Some(Mainboard {
            data,
            width,
            height,
            trace_count,
        })
    }

    fn get(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || x >= self.width {
            return None;
        };
        if y < 0 || y >= self.height {
            return None;
        };

        Some(self.data[(y * self.width + x) as usize])
    }
    fn set(&mut self, x: i32, y: i32, trace: u8) -> Option<u8> {
        if x < 0 || x >= self.width {
            return None;
        };
        if y < 0 || y >= self.height {
            return None;
        };

        let ret = self.data[(y * self.width + x) as usize];

        self.data[(y * self.width + x) as usize] = trace;
        return Some(ret);
    }

    fn print(&self) {
        for y in 0..self.height {
            println!(
                "{}",
                &str::from_utf8(
                    &self.data[(self.width * y) as usize..(self.width * (y + 1)) as usize]
                )
                .unwrap()
            )
        }
    }

    fn get_print_time(&self) -> u64 {
        let mut time: u64 = 0;
        for y in 0..self.height {
            for x in 0..self.width {
                if let Some(c) = self.get(x, y) {
                    time += base_cost(c) * (1 as u64 + y as u64 + (1000 * x as u64));
                }
            }
        }
        time
    }

    fn try_fill(&mut self, x: i32, y: i32) -> Option<u8> {
        let Some(ch) = self.get(x, y) else {
            return None;
        };
        if ch != b'.' {
            return None;
        }

        // Check if there are two connections that must be used.
        let mut connected_dir = Vec::new();
        for (offx, offy, dir) in [
            (x - 1, y, Direction::Left),
            (x + 1, y, Direction::Right),
            (x, y - 1, Direction::Up),
            (x, y + 1, Direction::Down),
        ] {
            let Some(ch) = self.get(offx, offy) else {
                continue;
            };
            if ch == b'.' {
                continue;
            }
            let possible_connections = can_be_connected_to(dir);
            if possible_connections.contains(&ch) {
                connected_dir.push(dir);
            }
        }
        if connected_dir.len() == 2 {
            let candidates1 = can_connect(connected_dir[0]);
            let candidates2 = can_connect(connected_dir[1]);
            for can in candidates1.iter() {
                if candidates2.contains(&can) {
                    self.set(x, y, *can);
                    return Some(*can);
                }
            }
        }
        // Check if there are only two connections that can be used.
        let mut connected_dir = Vec::new();
        for (offx, offy, dir) in [
            (x - 1, y, Direction::Left),
            (x + 1, y, Direction::Right),
            (x, y - 1, Direction::Up),
            (x, y + 1, Direction::Down),
        ] {
            let Some(ch) = self.get(offx, offy) else {
                continue;
            };
            let possible_connections = can_be_connected_to(dir);
            if possible_connections.contains(&ch) {
                connected_dir.push(dir);
            }
        }
        if connected_dir.len() == 2 {
            let candidates1 = can_connect(connected_dir[0]);
            let candidates2 = can_connect(connected_dir[1]);
            for can in candidates1.iter() {
                if candidates2.contains(&can) {
                    self.set(x, y, *can);
                    return Some(*can);
                }
            }
        }

        None
    }
    fn count_dots(&self) -> usize {
        self.data.iter().filter(|&c| *c == b'.').count()
    }

    fn get_single_gap(&mut self, x: i32, y: i32) -> Option<Gap> {
        let mut data = HashMap::new();
        let mut deque = VecDeque::new();
        deque.push_front((x, y));
        while let Some(p) = deque.pop_back() {
            if data.contains_key(&p) {
                continue;
            }
            let Some(c) = self.get(p.0, p.1) else {
                continue;
            };
            data.insert(p, c);
            if c == b'.' {
                deque.push_front((p.0 + 1, p.1));
                deque.push_front((p.0 - 1, p.1));
                deque.push_front((p.0, p.1 + 1));
                deque.push_front((p.0, p.1 - 1));
            }
        }
        let mut gap = Gap::new(data);
        if self.try_fill_gap(&mut gap) {
            return Some(gap);
        } else {
            return None;
        }
    }
    fn try_fill_gap(&mut self, gap: &mut Gap) -> bool {
        let mut blacklist = Vec::new();
        gap.blacklist.clear();
        let mut i = 0;
        while let Some(_) = gap.next() {
            self.apply_patch(&gap);
            for p in &gap.to_fill {
                if self
                    .check_if_loops(p.0, p.1)
                    .is_some_and(|l| l != self.trace_count)
                {
                    blacklist.push(i);
                    break;
                }
            }
            i += 1;
        }
        gap.blacklist = blacklist;
        gap.reset();
        self.apply_patch(&gap);
        let mut i = 0;
        while let Some(_) = gap.next() {
            self.apply_patch(&gap);
            i += 1;
        }
        if i > 1 {
            gap.reset();
            self.apply_patch(&gap);
            return true;
        }
        false
    }

    fn get_gaps(&mut self) -> Vec<Gap> {
        let mut gaps = Vec::new();
        let mut visited: HashSet<(i32, i32)> = HashSet::new();
        for y in 0..self.height {
            for x in 0..self.width {
                let Some(c) = self.get(x, y) else { continue };
                if c != b'.' {
                    continue;
                }
                if visited.contains(&(x, y)) {
                    continue;
                }
                let Some(gap) = self.get_single_gap(x, y) else {
                    continue;
                };
                visited.extend(gap.data.keys().cloned());
                gaps.push(gap);
            }
        }
        let mut len = usize::MAX;
        while len != gaps.len() {
            len = gaps.len();
            if gaps.len() == 1 {
                gaps[0].blacklist = vec![];
                return gaps;
            }
            gaps = gaps
                .into_iter()
                .filter_map(|mut g| {
                    if self.try_fill_gap(&mut g) {
                        Some(g)
                    } else {
                        None
                    }
                })
                .collect();
        }
        return gaps;
    }

    fn check_if_loops(&mut self, x: i32, y: i32) -> Option<usize> {
        let Some(c) = self.get(x, y) else {
            return None;
        };
        let first;
        if [b'|', b'-', b'L', b'F', b'J', b'7'].contains(&c) {
            first = (x, y, connections(c)[0]);
        } else {
            return None;
        }
        let mut points: Vec<_> = vec![first.clone()];
        loop {
            let point = points.last();
            let Some(point) = point else {
                return None;
            };
            let &(x, y, mut dir) = point;
            let (x, y) = match dir {
                Direction::Up => (x, y - 1),
                Direction::Down => (x, y + 1),
                Direction::Left => (x - 1, y),
                Direction::Right => (x + 1, y),
            };
            let Some(t) = self.get(x, y) else {
                return None;
            };
            if ![b'|', b'-', b'L', b'F', b'J', b'7'].contains(&t) {
                return None;
            }
            dir = connections(t)
                .iter()
                .filter(|&t| *t != dir.reverse())
                .nth(0)
                .expect("All traces have two ends.")
                .to_owned();
            if x == first.0 && y == first.1 {
                return Some(points.len());
            }
            points.push((x, y, dir));
        }
    }

    fn apply_patch(&mut self, gap: &Gap) {
        for p in gap.to_fill.clone() {
            self.set(p.0, p.1, gap.data.get(&p).unwrap().clone());
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Ord, Eq)]
enum Direction {
    Up,
    Down,
    Left,
    Right,
}

impl Direction {
    fn reverse(self) -> Self {
        match self {
            Direction::Up => Direction::Down,
            Direction::Down => Direction::Up,
            Direction::Left => Direction::Right,
            Direction::Right => Direction::Left,
        }
    }
}

fn can_be_connected_to(direction: Direction) -> &'static [u8] {
    match direction {
        Direction::Up => &[b'|', b'7', b'F', b'.'],
        Direction::Down => &[b'|', b'J', b'L', b'.'],
        Direction::Left => &[b'-', b'F', b'L', b'.'],
        Direction::Right => &[b'-', b'7', b'J', b'.'],
    }
}
fn can_connect(direction: Direction) -> &'static [u8] {
    match direction {
        Direction::Up => &[b'|', b'J', b'L'],
        Direction::Down => &[b'|', b'7', b'F'],
        Direction::Left => &[b'-', b'7', b'J'],
        Direction::Right => &[b'-', b'F', b'L'],
    }
}

fn connections(trace: u8) -> &'static [Direction] {
    match trace {
        b'|' => &[Direction::Up, Direction::Down],
        b'-' => &[Direction::Left, Direction::Right],
        b'F' => &[Direction::Right, Direction::Down],
        b'L' => &[Direction::Up, Direction::Right],
        b'J' => &[Direction::Up, Direction::Left],
        b'7' => &[Direction::Left, Direction::Down],
        _ => &[],
    }
}

fn base_cost(trace: u8) -> u64 {
    match trace {
        b'|' => 2,
        b'-' => 3,
        b'F' => 5,
        b'7' => 7,
        b'L' => 11,
        b'J' => 13,
        _ => 0,
    }
}

fn part1(mainboard: &mut Mainboard) {
    let mut changed = true;
    while changed {
        changed = false;
        for y in 0..mainboard.height {
            for x in 0..mainboard.width {
                if let Some(_) = mainboard.try_fill(x, y) {
                    changed = true;
                }
            }
        }
    }
    let mut time: u64 = 0;
    for y in 0..mainboard.height {
        for x in 0..mainboard.width {
            if let Some(c) = mainboard.get(x, y) {
                time += base_cost(c) * (1 as u64 + y as u64 + (1000 * x as u64));
            }
        }
    }
    mainboard.print();
    println!("Print time: {}", time);
}

#[derive(Debug, Clone)]
struct Gap {
    data: HashMap<(i32, i32), u8>,
    to_fill: Vec<(i32, i32)>,
    idx: usize,
    blacklist: Vec<usize>,
    iter_idx: usize,
}

const ORDERED_TRACES: &[u8] = &[b'.', b'|', b'-', b'L', b'F', b'J', b'7'];

impl Iterator for Gap {
    type Item = ();

    fn next(&mut self) -> Option<Self::Item> {
        'stack: loop {
            let point = self.to_fill[self.idx];
            let start = ORDERED_TRACES
                .iter()
                .enumerate()
                .find_map(|(i, t)| {
                    if *t == *self.data.get(&point).unwrap() {
                        Some(i)
                    } else {
                        None
                    }
                })
                .unwrap();
            for t in &ORDERED_TRACES[start + 1..] {
                if self.set_checked(point.0, point.1, *t).is_some() {
                    self.idx += 1;
                    if self.idx == self.to_fill.len() {
                        self.idx -= 1;
                        if self.blacklist.contains(&self.iter_idx) {
                            self.iter_idx += 1;
                            continue;
                        }
                        self.iter_idx += 1;
                        return Some(());
                    } else {
                        continue 'stack;
                    }
                }
            }
            for p in &self.to_fill[self.idx..] {
                self.data.insert(*p, b'.');
            }
            if self.idx > 0 {
                self.idx -= 1;
            } else {
                self.idx = 0;
                self.data
                    .extend(self.to_fill.iter().map(|p| (p.clone(), b'.')));
                break;
            }
        }
        self.iter_idx = 0;

        None
    }
}
impl Gap {
    fn new(data: HashMap<(i32, i32), u8>) -> Self {
        let to_fill = data
            .iter()
            .filter_map(|(&k, &v)| if v == b'.' { Some(k) } else { None })
            .collect();
        Gap {
            data,
            to_fill,
            idx: 0,
            blacklist: Vec::new(),
            iter_idx: 0,
        }
    }

    fn reset(&mut self) {
        self.idx = 0;
        self.data
            .extend(self.to_fill.iter().map(|p| (p.clone(), b'.')));
    }

    fn set_checked(&mut self, x: i32, y: i32, trace: u8) -> Option<u8> {
        // This function checks if all sides are properly connected and returns None if they cannot be.
        let Some(_) = self.data.get(&(x, y)) else {
            return None;
        };
        let mut must_connect = Vec::new();
        let mut can_connect = Vec::new();
        for (offx, offy, dir) in [
            (x - 1, y, Direction::Left),
            (x + 1, y, Direction::Right),
            (x, y - 1, Direction::Up),
            (x, y + 1, Direction::Down),
        ] {
            let Some(ch) = self.data.get(&(offx, offy)) else {
                continue;
            };
            let possible_connections = can_be_connected_to(dir);
            if possible_connections.contains(&ch) {
                if *ch != b'.' {
                    must_connect.push(dir);
                }
                can_connect.push(dir);
            }
        }
        if must_connect.len() > 2 {
            return None;
        }
        for conn in &must_connect {
            if !connections(trace).contains(&conn) {
                return None;
            }
        }
        for conn in connections(trace) {
            if !can_connect.contains(&conn) {
                return None;
            }
        }
        self.data.insert((x, y), trace);

        Some(trace)
    }
}

fn part2(mainboard: &mut Mainboard) {
    // Get first filled trace.
    let mut first = (0, 0, Direction::Down, 0, 0);
    'first: for y in 0..mainboard.height {
        for x in 0..mainboard.width {
            let Some(c) = mainboard.get(x, y) else {
                continue;
            };
            if [b'|', b'-', b'L', b'F', b'J', b'7'].contains(&c) {
                first = (x, y, connections(c)[0], 0, usize::MAX);
                break 'first;
            }
        }
    }

    // Get all gaps and assign them IDs.
    let mut gaps: HashMap<usize, Gap> = mainboard.get_gaps().into_iter().enumerate().collect();

    // Walk the mainboard and iterate gaps untill the first trace is reached.
    let mut points: Vec<_> = vec![first.clone()];
    while points.len() < mainboard.trace_count {
        let point = points.last();
        let Some(point) = point else {
            break;
        };
        let &(x, y, mut dir, mut steps, mut gap_id) = point;
        if point.0 == first.0 && point.1 == first.1 && point.3 != first.3 {
            while let Some(_) = points.pop_if(|p| p.4 == gap_id) {}
            continue;
        }
        let (x, y) = match dir {
            Direction::Up => (x, y - 1),
            Direction::Down => (x, y + 1),
            Direction::Left => (x - 1, y),
            Direction::Right => (x + 1, y),
        };
        let mut new_gap = gap_id;
        for (id, gap) in &gaps {
            if gap.to_fill.contains(&(x, y)) {
                if !points.iter().map(|p| p.4).any(|i| i == *id) {
                    new_gap = *id;
                }
                break;
            }
        }
        if new_gap != gap_id {
            let g = gaps
                .get_mut(&new_gap)
                .expect("All gaps were inserted before this.");
            let Some(_) = g.next() else {
                while let Some(_) = points.pop_if(|p| p.4 == gap_id) {}
                continue;
            };
            mainboard.apply_patch(g);
        }
        gap_id = new_gap;
        let Some(t) = mainboard.get(x, y) else { break };
        if ![b'|', b'-', b'L', b'F', b'J', b'7'].contains(&t) {
            break;
        }
        steps += 1;
        dir = connections(t)
            .iter()
            .filter(|&t| *t != dir.reverse())
            .nth(0)
            .expect("All traces have two ends.")
            .to_owned();
        points.push((x, y, dir, steps, gap_id));
    }
    if points
        .last()
        .expect("If there is no result, the solutions is bad.")
        .3
        == mainboard.trace_count
    {
        return;
    }
    println!("==========================================================================");
    mainboard.print();
    println!("Full mainboard print time: {}", mainboard.get_print_time());
}

fn main() {
    let input = "./src/input.txt";
    let mut mainboard = Mainboard::from_file(input).unwrap();
    // mainboard.print();
    part1(&mut mainboard);
    part2(&mut mainboard);
    // println!("dots: {}", mainboard.count_dots());
}
