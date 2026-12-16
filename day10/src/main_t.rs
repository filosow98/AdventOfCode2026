use std::{
    collections::{BinaryHeap, HashMap, VecDeque, hash_map::Entry},
    fs::read_to_string,
};

/// The trace_back_fn will be called with the position on the grid, as you walk the shortest path
/// from the shelter back to the start. It will include both the shelter (first call), and the start
/// (last call).
fn find_shelter<F: FnMut(usize)>(
    input: &[u8],
    cols: usize,
    rows: usize,
    start: usize,
    mut trace_back_fn: F,
) -> (usize, usize) {
    let mut open = BinaryHeap::<(std::cmp::Reverse<usize>, usize, usize)>::new();
    open.push((std::cmp::Reverse(0), start, usize::MAX));
    let mut best_so_far = vec![(usize::MAX, usize::MAX); input.len()].into_boxed_slice();
    best_so_far[start] = (0, usize::MAX);
    while let Some((std::cmp::Reverse(n_inst), pos, prev)) = open.pop() {
        if n_inst > best_so_far[pos].0 {
            // We already visited this position along a shorter path.
            continue;
        }
        best_so_far[pos] = (n_inst, prev);
        if input[pos] == b'S' {
            let mut i = pos;
            while i != usize::MAX {
                trace_back_fn(i);
                i = best_so_far[i].1;
            }
            return (pos, n_inst);
        }
        let (x, y) = (pos % (1 + cols), pos / (1 + cols));
        let next_inst_count = 1 + n_inst;
        if x < (cols - 1) {
            let next = pos + 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if x > 0 {
            let next = pos - 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if y < (rows - 1) {
            let next = pos + cols + 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
        if y > 0 {
            let next = pos - cols - 1;
            if input[next] != b'#' && best_so_far[next].0 > next_inst_count {
                open.push((std::cmp::Reverse(next_inst_count), next, pos));
            }
        }
    }
    unreachable!("Failed to find the shortest path for each robot.");
}

fn part_1(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|input| {
            let input = input.trim();
            let cols = input.find("\n").expect("Cannot find newline");
            let rows = input.len() / (1 + cols);
            let input = input.as_bytes();
            input
                .iter()
                .enumerate()
                .filter_map(move |(i, c)| if *c == b'@' { Some(i) } else { None })
                .map(move |robot_pos| -> usize {
                    find_shelter(input, cols, rows, robot_pos, |_| {}).1
                })
                .sum::<usize>()
        })
        .product()
}

fn tile_neighbors(grid: &[u8], cols: u16) -> Box<[[Option<u16>; 4]]> {
    grid.iter()
        .enumerate()
        .map(|(i, &g)| {
            if g == b'#' || g == b'\n' {
                [None; 4]
            } else {
                [i + 1, i - cols as usize - 1, i - 1, i + cols as usize + 1].map(|j| {
                    if grid[j] != b'#' && grid[j] != b'\n' {
                        Some(j as u16)
                    } else {
                        None
                    }
                })
            }
        })
        .collect()
}

fn fast_march_heuristic(grid: &[u8], neighbors: &[[Option<u16>; 4]], h: &mut [u32]) {
    debug_assert_eq!(grid.len(), h.len());
    h.fill(u32::MAX);
    let mut queue = VecDeque::from_iter(grid.iter().enumerate().filter_map(|(i, &c)| {
        if c == b'S' {
            Some((i as u16, 0u32))
        } else {
            None
        }
    }));
    while let Some((pos, dist)) = queue.pop_front() {
        h[pos as usize] = h[pos as usize].min(dist);
        let next_dist = dist + 1;
        queue.extend(
            (0usize..4).filter_map(|dir| match neighbors[pos as usize][dir] {
                Some(next_pos) if h[next_pos as usize] > next_dist => Some((next_pos, next_dist)),
                _ => None,
            }),
        );
    }
}

fn part_2(input: &str) -> usize {
    input
        .trim()
        .split("\n\n")
        .map(|input| -> usize {
            let input = input.trim();
            let cols = input.find("\n").expect("Cannot find newline") as u16;
            let input = input.as_bytes();
            let neighbors = tile_neighbors(input, cols);
            let mut open = BinaryHeap::<(std::cmp::Reverse<u32>, u32, Box<[u16]>)>::new();
            let init_pos: Box<[u16]> = input
                .iter()
                .enumerate()
                .filter_map(|(pos, &tile)| if tile == b'@' { Some(pos as u16) } else { None })
                .collect();
            let mut h_cost = vec![u32::MAX; input.len()].into_boxed_slice();
            fast_march_heuristic(input, &neighbors, &mut h_cost);
            open.push((
                std::cmp::Reverse(
                    init_pos
                        .iter()
                        .map(|p| h_cost[*p as usize] as u32)
                        .max()
                        .expect("Cannot find the max h"),
                ),
                0,
                init_pos.clone(),
            ));
            let mut g_cost_map = HashMap::<Box<[u16]>, u32>::new();
            g_cost_map.insert(init_pos.clone(), 0);
            while let Some((std::cmp::Reverse(_h), g, pos)) = open.pop() {
                if pos.iter().all(|p| input[*p as usize] == b'S') {
                    return g as usize;
                }
                if match g_cost_map.entry(pos.clone()) {
                    Entry::Occupied(occupied) => g > *occupied.get(),
                    Entry::Vacant(_) => false,
                } {
                    continue;
                }
                let tentative_g = g + 1;
                open.extend([0usize, 1, 2, 3].iter().filter_map(|dir| {
                    let mut next_h = 0;
                    let next_pos: Box<[u16]> = pos
                        .iter()
                        .map(|p| {
                            let next_pos = neighbors[*p as usize][*dir as usize].unwrap_or(*p);
                            next_h = next_h.max(h_cost[next_pos as usize]);
                            next_pos
                        })
                        .collect();
                    if next_pos != pos
                        && match g_cost_map.entry(next_pos.clone()) {
                            Entry::Occupied(mut occupied) => {
                                if tentative_g < *occupied.get() {
                                    occupied.insert(tentative_g);
                                    true
                                } else {
                                    false
                                }
                            }
                            Entry::Vacant(vacant) => {
                                vacant.insert_entry(tentative_g);
                                true
                            }
                        }
                    {
                        Some((
                            std::cmp::Reverse(next_h + tentative_g),
                            tentative_g,
                            next_pos,
                        ))
                    } else {
                        None
                    }
                }));
            }
            unreachable!("Cannot find solution.");
        })
        .product()
}
fn main() {
    let input = read_to_string("./src/input.txt");
    println!("{}", part_2(&input.unwrap()));
}
