use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::File,
    io::{BufRead, BufReader},
    rc::Rc,
};

fn get_connections(path: &str) -> Result<HashMap<i32, Vec<i32>>, Box<dyn std::error::Error>> {
    let file = File::open(path)?;
    let reader = BufReader::new(file);
    let mut connections = HashMap::new();
    for line in reader.lines().filter_map(|l| l.ok()) {
        let (light, conns) = line.split_once('-').unwrap();
        let light = light.parse::<i32>().unwrap();
        for conn in conns.split(',') {
            let conn = conn.parse::<i32>().unwrap();
            connections
                .entry(light)
                .and_modify(|v: &mut Vec<i32>| v.push(conn))
                .or_insert(vec![conn]);
            connections
                .entry(conn)
                .and_modify(|v: &mut Vec<i32>| v.push(light))
                .or_insert(vec![light]);
        }
    }
    Ok(connections)
}

#[derive(Debug)]
struct LightNode {
    id: i32,
    dist: i32,
    prev: Option<Rc<LightNode>>,
}

impl Clone for LightNode {
    fn clone(&self) -> Self {
        let prev = match self.prev {
            None => None,
            Some(ref p) => Some(Rc::clone(p)),
        };
        Self {
            id: self.id.clone(),
            dist: self.dist.clone(),
            prev,
        }
    }
}

impl LightNode {
    fn new(id: i32) -> Self {
        LightNode {
            id,
            dist: 0,
            prev: None,
        }
    }
    fn move_to(&self, id: i32) -> Self {
        LightNode {
            id,
            dist: self.dist + 1,
            prev: Some(Rc::new(self.clone())),
        }
    }
}

fn get_corners(connections: &HashMap<i32, Vec<i32>>, first_corner: i32) -> Vec<LightNode> {
    let mut visited = HashSet::new();
    let first_corner = LightNode::new(first_corner);
    let mut deque = VecDeque::from([first_corner]);
    let mut corners = vec![];
    while let Some(node) = deque.pop_back() {
        if visited.contains(&node.id) {
            continue;
        }
        visited.insert(node.id);
        let conns = connections.get(&node.id).unwrap();
        if conns.len() == 2 {
            corners.push(node.clone());
        }
        for conn in conns {
            deque.push_front(node.move_to(*conn));
        }
    }
    corners
}

fn get_positions(
    connections: &HashMap<i32, Vec<i32>>,
    mut corners: Vec<LightNode>,
) -> HashMap<i32, (i32, i32)> {
    let mut positions = HashMap::new();

    corners.sort_by_key(|node| node.dist);

    let corner_right_down = corners.get(1).unwrap();
    positions.insert(corner_right_down.id, (corner_right_down.dist, 0));
    let mut corn = corner_right_down.clone();
    loop {
        positions.insert(corn.id, (corn.dist, 0));
        if corn.prev.is_some() {
            corn = (*corn.prev.unwrap()).clone();
        } else {
            break;
        }
    }

    let corner_left_up = corners.get(2).unwrap();
    positions.insert(corner_left_up.id, (0, corner_left_up.dist));
    let mut corn = corner_left_up.clone();
    loop {
        positions.insert(corn.id, (0, corn.dist));
        if corn.prev.is_some() {
            corn = (*corn.prev.unwrap()).clone();
        } else {
            break;
        }
    }

    let mut visited = HashSet::new();
    let first_corner = corners.get(0).unwrap().clone();
    let mut deque = VecDeque::from([first_corner]);
    while let Some(node) = deque.pop_back() {
        if visited.contains(&node.id) {
            continue;
        }
        visited.insert(node.id);
        let conns = connections.get(&node.id).unwrap();
        let x = conns
            .iter()
            .filter_map(|node| positions.get(node))
            .map(|node| node.0)
            .max()
            .unwrap();
        let y = conns
            .iter()
            .filter_map(|node| positions.get(node))
            .map(|node| node.1)
            .max()
            .unwrap();

        if !positions.contains_key(&node.id) {
            positions.insert(node.id, (x, y));
        }
        for conn in conns {
            deque.push_front(node.move_to(*conn));
        }
    }
    positions
}

fn get_middle(map: HashMap<i32, (i32, i32)>) -> i32 {
    let middle_x = map.iter().max_by_key(|(_, pos)| pos.0).unwrap().1.0 / 2;
    let middle_y = map.iter().max_by_key(|(_, pos)| pos.1).unwrap().1.1 / 2;
    *map.iter()
        .find_map(|(light, pos)| {
            if *pos == (middle_x, middle_y) {
                Some(light)
            } else {
                None
            }
        })
        .unwrap()
}

fn part1(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let connections = get_connections(path)?;
    let first_corner = *connections
        .iter()
        .find(|(_, conn)| conn.len() == 2)
        .unwrap()
        .0;

    let corners = get_corners(&connections, first_corner);
    let positions = get_positions(&connections, corners.clone());
    let middle = get_middle(positions);
    println!("Middle light id: {}", middle);
    Ok(())
}
fn part2(path: &str) -> Result<(), Box<dyn std::error::Error>> {
    let connections = get_connections(path)?;
    let first_corner = *connections
        .iter()
        .find(|(_, conn)| conn.len() == 2)
        .unwrap()
        .0;

    let corners = get_corners(&connections, first_corner);
    let positions = get_positions(&connections, corners.clone());
    let light2026 = *positions.get(&2026).unwrap();
    // True positions are [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let true_one = [47, 30];
    let true_two = [29, 59];
    let true_vec_one_to_two = [true_two[0] - true_one[0], true_two[1] - true_one[1]];
    let one = *positions.get(&1).unwrap();
    let two = *positions.get(&2).unwrap();
    let mut vec_one_to_two = [two.0 - one.0, two.1 - one.1];
    let mut vec_one_to_2026 = [light2026.0 - one.0, light2026.1 - one.1];
    for i in 0..10 {
        if i == 9 {
            panic!("There needs to be at least one orientation found.")
        }
        if vec_one_to_two == true_vec_one_to_two {
            break;
        }
        if i == 4 {
            // Flip
            vec_one_to_2026 = [vec_one_to_2026[0], -vec_one_to_2026[1]];
            vec_one_to_two = [vec_one_to_two[0], -vec_one_to_two[1]]
        } else {
            // Rotate
            vec_one_to_2026 = [vec_one_to_2026[1], -vec_one_to_2026[0]];
            vec_one_to_two = [vec_one_to_two[1], -vec_one_to_two[0]]
        }
    }
    let pos2026 = [
        true_one[0] + vec_one_to_2026[0],
        true_one[1] + vec_one_to_2026[1],
    ];
    println!("Position of light 2026 is: {},{}", pos2026[0], pos2026[1]);

    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let input = "./src/input.txt";
    part1(input)?;
    part2(input)?;
    Ok(())
}
