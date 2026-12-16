use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, HashSet, VecDeque, hash_map::Entry},
    fs::File,
    io::{BufRead, BufReader},
};

#[derive(Debug, Hash, Eq, PartialEq, Clone, Copy, PartialOrd, Ord)]
struct Robot {
    x: u16,
    y: u16,
}

impl Robot {
    fn new(x: u16, y: u16) -> Self {
        Robot { x, y }
    }

    fn get_tile(&self, map: &HashMap<(u16, u16), u8>) -> Option<u8> {
        map.get(&(self.x, self.y)).copied()
    }

    fn pos(&self) -> (u16, u16) {
        (self.x, self.y)
    }
}

fn get_map_and_robots(
    input: &str,
) -> (
    HashMap<(u16, u16), u8>,
    HashMap<(u16, u16), u16>,
    Vec<Vec<Robot>>,
) {
    let mut map = HashMap::new();
    let mut robots = Vec::new();
    let mut shelters = Vec::new();
    let file = File::open(input).unwrap();
    let reader = BufReader::new(file);
    for (y, line) in reader.lines().map(|l| l.unwrap()).enumerate() {
        let mut robot_line = Vec::new();
        let mut shelter_line = Vec::new();
        for (x, byte) in line.bytes().enumerate() {
            let tile = match byte {
                b'#' => b'#',
                b'@' => {
                    robot_line.push(Robot::new(x as u16, y as u16));
                    b'.'
                }
                b'.' => b'.',
                b'S' => {
                    shelter_line.push((x as u16, y as u16));
                    b'S'
                }
                _ => panic!(),
            };
            map.insert((x as u16, y as u16), tile);
        }
        if robot_line.len() > 0 {
            robots.push(robot_line);
        }
        if shelter_line.len() > 0 {
            shelters.push(shelter_line);
        }
    }
    let mut dist_map: HashMap<(u16, u16), u16> = HashMap::new();
    for shel_line in &shelters {
        for shel in shel_line {
            let mut visited = HashSet::new();
            let start: (u16, u16, u16) = (shel.0, shel.1, 0);
            let mut deque = VecDeque::new();
            deque.push_front(start);
            while let Some(s) = deque.pop_back() {
                let (x, y, dist) = s;
                let p = (x, y);
                if visited.contains(&p) {
                    continue;
                }
                visited.insert(p.clone());
                let Some(t) = map.get(&p) else {
                    continue;
                };
                if *t == b'#' {
                    continue;
                }
                dist_map.insert(p, dist);
                deque.push_front((x + 1, y, dist + 1));
                deque.push_front((x - 1, y, dist + 1));
                deque.push_front((x, y + 1, dist + 1));
                deque.push_front((x, y - 1, dist + 1));
            }
        }
    }

    return (map, dist_map, robots);
}

fn part1(input: &str) {
    let (map, dist_map, robots) = get_map_and_robots(input);
    let mut product: u64 = 1;
    let mut sum;
    for line in robots {
        sum = 0;
        for robot in line {
            let start_cost = *dist_map.get(&robot.pos()).unwrap();
            let mut heap = BinaryHeap::new();
            heap.push((Reverse(start_cost), 0, robot));
            let mut g_cost_map = HashMap::new();
            g_cost_map.insert(robot.pos(), 0);
            let mut distance = None;

            while let Some((Reverse(_), g, robot)) = heap.pop() {
                if robot.get_tile(&map) == Some(b'S') {
                    distance = Some(g);
                    break;
                }
                if match g_cost_map.entry(robot.pos()) {
                    Entry::Occupied(occupied_entry) => g > *occupied_entry.get(),
                    Entry::Vacant(_vacant_entry) => false,
                } {
                    continue;
                }
                let next_g = g + 1;
                heap.extend(
                    [
                        |(x, y)| Robot::new(x + 1, y),
                        |(x, y)| Robot::new(x - 1, y),
                        |(x, y)| Robot::new(x, y + 1),
                        |(x, y)| Robot::new(x, y - 1),
                    ]
                    .iter()
                    .filter_map(|cl| {
                        let mut next_robot = cl(robot.pos());

                        let next_h: u16;
                        if dist_map.contains_key(&next_robot.pos()) {
                            next_h = *dist_map.get(&next_robot.pos()).unwrap();
                        } else {
                            next_robot = robot;
                            next_h = *dist_map.get(&robot.pos()).unwrap();
                        }
                        if next_robot != robot
                            && match g_cost_map.entry(next_robot.pos()) {
                                Entry::Occupied(mut occupied_entry) => {
                                    if next_g < *occupied_entry.get() {
                                        occupied_entry.insert(next_g);
                                        true
                                    } else {
                                        false
                                    }
                                }
                                Entry::Vacant(vacant_entry) => {
                                    vacant_entry.insert_entry(next_g);
                                    true
                                }
                            }
                        {
                            Some((Reverse(next_h + next_g), next_g, next_robot))
                        } else {
                            None
                        }
                    }),
                );
            }
            sum += distance.unwrap();
        }
        product *= sum as u64;
    }
    println!("Product of all distances: {}", product);
}

fn part2(input: &str) {
    let (map, dist_map, robots) = get_map_and_robots(input);
    let max_cost = |robots: &[Robot]| {
        robots
            .iter()
            .map(|r| *dist_map.get(&r.pos()).unwrap())
            .max()
            .unwrap()
    };
    let mut product: u64 = 1;
    for rbts in robots {
        let start_cost = max_cost(&rbts);
        let mut heap = BinaryHeap::new();
        heap.push((Reverse(start_cost), 0, rbts.clone()));
        let mut g_cost_map = HashMap::new();
        g_cost_map.insert(rbts.clone(), 0);
        let mut distance = None;

        while let Some((Reverse(_), g, rbts)) = heap.pop() {
            if rbts.iter().all(|r| r.get_tile(&map) == Some(b'S')) {
                distance = Some(g);
                break;
            }
            if match g_cost_map.entry(rbts.clone()) {
                Entry::Occupied(occupied_entry) => g > *occupied_entry.get(),
                Entry::Vacant(_vacant_entry) => false,
            } {
                continue;
            }
            let next_g = g + 1;
            heap.extend(
                [
                    |(x, y)| Robot::new(x + 1, y),
                    |(x, y)| Robot::new(x - 1, y),
                    |(x, y)| Robot::new(x, y + 1),
                    |(x, y)| Robot::new(x, y - 1),
                ]
                .iter()
                .filter_map(|cl| {
                    let mut next_rbts = Vec::with_capacity(rbts.len());
                    let mut next_h: u16 = 0;
                    for rbt in rbts.iter() {
                        let mut next_rbt = cl(rbt.pos());

                        if dist_map.contains_key(&next_rbt.pos()) {
                            next_h = next_h.max(*dist_map.get(&next_rbt.pos()).unwrap());
                        } else {
                            next_rbt = rbt.clone();
                            next_h = next_h.max(*dist_map.get(&rbt.pos()).unwrap());
                        }
                        next_rbts.push(next_rbt);
                    }
                    if next_rbts != rbts
                        && match g_cost_map.entry(next_rbts.clone()) {
                            Entry::Occupied(mut occupied_entry) => {
                                if next_g < *occupied_entry.get() {
                                    occupied_entry.insert(next_g);
                                    true
                                } else {
                                    false
                                }
                            }
                            Entry::Vacant(vacant_entry) => {
                                vacant_entry.insert_entry(next_g);
                                true
                            }
                        }
                    {
                        Some((Reverse(next_h + next_g), next_g, next_rbts))
                    } else {
                        None
                    }
                }),
            );
        }
        product *= distance.unwrap() as u64;
    }
    println!("Product of all distances: {}", product);
}

fn main() {
    let input = "./src/input.txt";
    part1(input);
    part2(input);
}
