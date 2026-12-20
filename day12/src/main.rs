use std::{
    cmp::Reverse,
    collections::{BTreeMap, BTreeSet, BinaryHeap, VecDeque},
    fs::read_to_string,
    str::Split,
};

#[derive(Debug, Clone, Ord, Eq, PartialEq, PartialOrd)]
struct Room {
    label: i32,
    recursive: Vec<u8>,
    mundane: Vec<u8>,
    size: i32,
}

impl Room {
    fn new(label: i32, recursive: Vec<u8>, mundane: Vec<u8>) -> Room {
        let size = (recursive.len() as f32).sqrt() as i32;
        Room {
            label,
            recursive,
            mundane,
            size,
        }
    }

    fn get_recursive(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || x >= self.size {
            return None;
        }
        if y < 0 || y >= self.size {
            return None;
        }

        return Some(self.recursive[(y * self.size + x) as usize]);
    }
    fn get_mundane(&self, x: i32, y: i32) -> Option<u8> {
        if x < 0 || x >= self.size {
            return None;
        }
        if y < 0 || y >= self.size {
            return None;
        }

        return Some(self.mundane[(y * self.size + x) as usize]);
    }
}

#[derive(Debug, Clone, Copy, Ord, Eq, PartialEq, PartialOrd)]
enum Side {
    Left,
    Right,
    Up,
    Down,
}

impl Side {
    fn reverse(&self) -> Self {
        match self {
            Side::Left => Side::Right,
            Side::Right => Side::Left,
            Side::Up => Side::Down,
            Side::Down => Side::Up,
        }
    }
}

fn parse_input(input: &str) -> (BTreeMap<i32, Room>, i32) {
    let content = read_to_string(input).unwrap();
    let mut size = 0;
    (
        content
            .split("\n\n\n")
            .map(|room| {
                let mut r = room.split("\n\n");

                let label = r.next().unwrap().as_bytes()[6];
                let mut to_byte_vec = |ro: &mut Split<'_, &str>| {
                    ro.next()
                        .unwrap()
                        .lines()
                        .map(|l| {
                            size = l.len();
                            l.as_bytes()
                        })
                        .flatten()
                        .map(|c| c.to_owned())
                        .collect()
                };
                let recursive = to_byte_vec(&mut r);
                let mundane = to_byte_vec(&mut r);
                (label as i32, Room::new(label as i32, recursive, mundane))
            })
            .collect(),
        size as i32,
    )
}

#[derive(Debug, Clone, Copy, Ord, Eq, PartialEq, PartialOrd)]
struct Door {
    room: i32,
    side: Side,
    edge_position: i64,
}

impl Door {
    fn new(room: i32, side: Side, edge_position: i64) -> Self {
        Self {
            room,
            side,
            edge_position,
        }
    }
}

fn init_door_cache(
    rooms: &BTreeMap<i32, Room>,
) -> BTreeMap<(i32, i32, Side), Vec<(i64, Door, Door)>> {
    let mut cache = BTreeMap::new();
    for room in rooms.values() {
        for (side, point) in (0..room.size)
            .map(|r| (Side::Left, (0, r)))
            .chain((0..room.size).map(|r| (Side::Right, (room.size - 1, r))))
            .chain((0..room.size).map(|r| (Side::Down, (r, room.size - 1))))
            .chain((0..room.size).map(|r| (Side::Up, (r, 0))))
        {
            let start_door = match side {
                Side::Left => Door::new(room.label, side, point.1 as i64),
                Side::Right => Door::new(room.label, side, point.1 as i64),
                Side::Up => Door::new(room.label, side, point.0 as i64),
                Side::Down => Door::new(room.label, side, point.0 as i64),
            };
            let mut exit_doors = Vec::new();
            let mut visited = BTreeSet::new();
            let mut deque = VecDeque::from([(0, point)]);
            while let Some((dist, p)) = deque.pop_back() {
                if visited.contains(&p) {
                    continue;
                }
                visited.insert(p);
                if let Some(tile) = room.get_mundane(p.0, p.1) {
                    match tile {
                        b'#' => continue,
                        b'.' => deque.extend([
                            (dist + 1, (p.0, p.1 + 1)),
                            (dist + 1, (p.0, p.1 - 1)),
                            (dist + 1, (p.0 + 1, p.1)),
                            (dist + 1, (p.0 - 1, p.1)),
                        ]),
                        _ => panic!(),
                    }
                } else {
                    let door = match p {
                        (-1, y) => Door::new(room.label, Side::Left, y as i64),
                        (s, y) if s == room.size => Door::new(room.label, Side::Right, y as i64),
                        (x, -1) => Door::new(room.label, Side::Up, x as i64),
                        (x, s) if s == room.size => Door::new(room.label, Side::Down, x as i64),
                        _ => panic!(),
                    };
                    if door != start_door {
                        exit_doors.push((dist, start_door.clone(), door));
                    }
                }
            }
            if exit_doors.len() > 0 {
                exit_doors.sort();
                cache.insert((start_door.room, 0, side), exit_doors);
            }
        }
    }
    cache
}

fn move_on_level(
    room: &Room,
    cache: &mut BTreeMap<(i32, i32, Side), Vec<(i64, Door, Door)>>,
    level: i32,
    size: i32,
) {
    for (side, point) in (0..size)
        .map(|r| (Side::Left, (0, r)))
        .chain((0..size).map(|r| (Side::Right, (size - 1, r))))
        .chain((0..size).map(|r| (Side::Down, (r, size - 1))))
        .chain((0..size).map(|r| (Side::Up, (r, 0))))
    {
        let Some(tile) = room.get_recursive(point.0, point.1) else {
            continue;
        };
        let Some(paths) = cache.get(&(tile as i32, level - 1, side)) else {
            continue;
        };
        let mut exit_doors = Vec::new();
        let mut visited_dest = BTreeMap::new();
        let mut heap = BinaryHeap::new();
        let Some((_, start_entry, _)) = paths.get(0) else {
            continue;
        };
        heap.push((Reverse(0), start_entry.clone(), point));
        while let Some((Reverse(dist), current_entry, p)) = heap.pop() {
            let Some(tile) = room.get_recursive(p.0, p.1) else {
                continue;
            };
            let Some(paths) = cache.get(&(tile as i32, level - 1, current_entry.side)) else {
                continue;
            };
            visited_dest.insert((current_entry.clone(), p), dist);
            for (current_dist, _, current_exit) in paths {
                let next_dist = current_dist + dist;
                match visited_dest.entry((*current_exit, p)) {
                    std::collections::btree_map::Entry::Vacant(vacant_entry) => {
                        vacant_entry.insert(next_dist);
                    }
                    std::collections::btree_map::Entry::Occupied(mut occupied_entry) => {
                        if next_dist < *occupied_entry.get() {
                            occupied_entry.insert(next_dist);
                        } else {
                            continue;
                        }
                    }
                }
                let next_p = match current_exit.side {
                    Side::Left => (p.0 - 1, p.1),
                    Side::Right => (p.0 + 1, p.1),
                    Side::Up => (p.0, p.1 - 1),
                    Side::Down => (p.0, p.1 + 1),
                };
                let Some(tile) = room.get_recursive(next_p.0, next_p.1) else {
                    if *start_entry != *current_exit {
                        let mut exit_door = current_exit.clone();
                        exit_door.room = room.label;
                        exit_door.edge_position *= room.size as i64;
                        exit_door.edge_position += match exit_door.side {
                            Side::Left | Side::Right => exit_door.edge_position + p.1 as i64,
                            Side::Up | Side::Down => exit_door.edge_position + p.0 as i64,
                        };
                        let mut level_entry_door = start_entry.clone();
                        level_entry_door.room = room.label;
                        level_entry_door.edge_position *= room.size as i64;
                        level_entry_door.edge_position += match level_entry_door.side {
                            Side::Left | Side::Right => level_entry_door.edge_position + p.1 as i64,
                            Side::Up | Side::Down => level_entry_door.edge_position + p.0 as i64,
                        };
                        exit_doors.push((*current_dist + dist, level_entry_door, exit_door));
                    }
                    continue;
                };
                let Some(opposite_doors) =
                    cache.get(&(tile as i32, level - 1, current_exit.side.reverse()))
                else {
                    continue;
                };
                let Some((_, next_entry, _)) = opposite_doors
                    .iter()
                    .find(|(_, _, d)| current_exit.edge_position == d.edge_position)
                else {
                    continue;
                };

                heap.push((Reverse(next_dist), *next_entry, next_p));
            }
        }
        if exit_doors.len() > 0 {
            cache.insert((room.label, level, start_entry.side), exit_doors);
        }
    }
}

fn part1(input: &str) {
    let (rooms, size) = parse_input(input);
    let mut cache = init_door_cache(&rooms);

    for level in 1..=9 {
        for room in rooms.values() {
            move_on_level(room, &mut cache, level, size);
        }
    }
    let mut candidates: Vec<_> = cache
        .get(&(b'T' as i32, 9, Side::Left))
        .unwrap()
        .iter()
        .filter_map(|(dist, _, end)| {
            if end.side == Side::Right {
                Some((*dist, *end))
            } else {
                None
            }
        })
        .collect();
    candidates.sort();
    println!("Best path length: {}", candidates[0].0 - 1); // Remove starting position from distance.
}

fn main() {
    let input = "./src/input.txt";
    part1(input);
}
