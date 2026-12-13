use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
};

use common::{Grid, RawLines, Tile, get_input_file, grid_from_raw_lines, read_from_file};

enum ParseState {
    NewRoom,
    Recursive,
    Mundane,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
enum Direction {
    North,
    South,
    East,
    West,
}

impl Direction {
    const COUNT: usize = 4;
    const fn as_usize(self) -> usize {
        match self {
            Self::North => 0,
            Self::South => 1,
            Self::East => 2,
            Self::West => 3,
        }
    }

    fn from_usize(index: usize) -> Self {
        match index {
            0 => Self::North,
            1 => Self::South,
            2 => Self::East,
            3 => Self::West,
            _ => panic!("Invalid index: {index}"),
        }
    }
}

const EMPTY: Tile = '.';
const BLOCKED: Tile = '#';

type Coord = (usize, usize);

type OpeningsTable = [Coord; Direction::COUNT];
type DistanceMatrix = [[Option<usize>; Direction::COUNT]; Direction::COUNT];
type WeightMap = HashMap<char, DistanceMatrix>;

struct Room {
    name: char,
    recursive: Grid,
    distances: DistanceMatrix,
}

fn find_opening_on_column(grid: &Grid, col_index: usize) -> Coord {
    for row_index in 0..grid.len() {
        if grid[row_index][col_index] == EMPTY {
            return (row_index, col_index);
        }
    }
    panic!("Expect at least one opening!");
}

fn find_opening_on_row(grid: &Grid, row_index: usize) -> Coord {
    for col_index in 0..grid[0].len() {
        if grid[row_index][col_index] == EMPTY {
            return (row_index, col_index);
        }
    }
    panic!("Expect at least one opening!");
}

fn shortest_path_between_points_on_grid(grid: &Grid, start: Coord, end: Coord) -> Option<usize> {
    // Simply use BFS to find shortest path
    let mut shortest_path = vec![vec![usize::MAX; grid[0].len()]; grid.len()];

    shortest_path[start.0][start.1] = 0;

    let mut next_steps = VecDeque::new();
    next_steps.push_back(start);
    while let Some(next_step) = next_steps.pop_front() {
        let (row_index, col_index) = next_step;

        let distance_here = shortest_path[row_index][col_index];

        if row_index > 0
            && grid[row_index - 1][col_index] != BLOCKED
            && distance_here + 1 < shortest_path[row_index - 1][col_index]
        {
            shortest_path[row_index - 1][col_index] = distance_here + 1;
            next_steps.push_back((row_index - 1, col_index));
        }

        if col_index > 0
            && grid[row_index][col_index - 1] != BLOCKED
            && distance_here + 1 < shortest_path[row_index][col_index - 1]
        {
            shortest_path[row_index][col_index - 1] = distance_here + 1;
            next_steps.push_back((row_index, col_index - 1));
        }

        if row_index < grid.len() - 1
            && grid[row_index + 1][col_index] != BLOCKED
            && distance_here + 1 < shortest_path[row_index + 1][col_index]
        {
            shortest_path[row_index + 1][col_index] = distance_here + 1;
            next_steps.push_back((row_index + 1, col_index));
        }

        if col_index < grid[0].len() - 1
            && grid[row_index][col_index + 1] != BLOCKED
            && distance_here + 1 < shortest_path[row_index][col_index + 1]
        {
            shortest_path[row_index][col_index + 1] = distance_here + 1;
            next_steps.push_back((row_index, col_index + 1));
        }
    }

    let final_shortest_path = shortest_path[end.0][end.1];
    if final_shortest_path == usize::MAX {
        None
    } else {
        Some(final_shortest_path)
    }
}

fn calcuate_distances(grid: &Grid, openings: &OpeningsTable) -> DistanceMatrix {
    let mut distances = DistanceMatrix::default();

    for start_index in 0..Direction::COUNT {
        for end_index in 0..Direction::COUNT {
            if start_index == end_index {
                continue;
            }
            if let Some(value) = distances[end_index][start_index] {
                distances[start_index][end_index] = Some(value);
                continue;
            }
            // Do the search between points
            distances[start_index][end_index] = shortest_path_between_points_on_grid(
                grid,
                openings[start_index],
                openings[end_index],
            );
        }
    }

    distances
}

impl Room {
    fn new(name: char, recursive: Grid, mundane: Grid) -> Self {
        // Precompute entry and exit points, as well as graph of nodes

        let openings = [
            find_opening_on_row(&mundane, 0),
            find_opening_on_row(&mundane, mundane.len() - 1),
            find_opening_on_column(&mundane, mundane[0].len() - 1),
            find_opening_on_column(&mundane, 0),
        ];

        let distances = calcuate_distances(&mundane, &openings);

        Self {
            name,
            recursive,
            distances,
        }
    }

    fn from_lines(lines: RawLines) -> Vec<Self> {
        let mut state = ParseState::NewRoom;

        let mut rooms = vec![];

        let mut room_name = char::default();
        let mut recursive_room = vec![];
        let mut mundane_room = vec![];
        for line in lines {
            match state {
                ParseState::NewRoom => {
                    if line.is_empty() {
                        continue;
                    }
                    let words = line.split_whitespace().collect::<Vec<_>>();
                    let room_name_str = words[1];
                    room_name = room_name_str.chars().collect::<Vec<_>>()[1];
                    state = ParseState::Recursive;
                }
                ParseState::Recursive => {
                    if line.is_empty() && recursive_room.is_empty() {
                        continue;
                    }
                    if line.is_empty() {
                        state = ParseState::Mundane;
                        continue;
                    }
                    recursive_room.push(line);
                }
                ParseState::Mundane => {
                    if line.is_empty() && mundane_room.is_empty() {
                        continue;
                    }
                    if line.is_empty() {
                        rooms.push(Self::new(
                            room_name,
                            grid_from_raw_lines(recursive_room),
                            grid_from_raw_lines(mundane_room),
                        ));
                        recursive_room = vec![];
                        mundane_room = vec![];
                        state = ParseState::NewRoom;
                        continue;
                    }
                    mundane_room.push(line);
                }
            }
        }
        rooms.push(Self::new(
            room_name,
            grid_from_raw_lines(recursive_room),
            grid_from_raw_lines(mundane_room),
        ));
        rooms
    }
}

// Given a recursive room, construct a graph of the nodes, with nodes being a Direction and a Coord

type RoomMap = HashMap<char, Room>;

type HyperCoord = (usize, usize, Direction);

#[derive(Clone, Default)]
struct Node {
    connections: Vec<HyperCoord>,
    weights: Vec<usize>,
}

impl Node {
    fn add_edge(&mut self, other: HyperCoord, weight: usize) {
        self.connections.push(other);
        self.weights.push(weight);
    }
}

struct RecursiveGraph {
    nodes: Vec<Vec<Vec<Node>>>,
}

impl RecursiveGraph {
    fn new(num_rows: usize, num_cols: usize) -> Self {
        Self {
            nodes: vec![vec![vec![Node::default(); Direction::COUNT]; num_cols]; num_rows],
        }
    }

    fn add_edge(&mut self, start: HyperCoord, end: HyperCoord, weight: usize) {
        self.nodes[start.0][start.1][start.2.as_usize()].add_edge(end, weight);
        self.nodes[end.0][end.1][end.2.as_usize()].add_edge(start, weight);
    }
}

fn dijkstras_algorithm(graph: &RecursiveGraph, start: HyperCoord) -> Vec<Vec<Vec<usize>>> {
    let mut shortest_distance =
        vec![
            vec![vec![usize::MAX; graph.nodes[0][0].len()]; graph.nodes[0].len()];
            graph.nodes.len()
        ];

    shortest_distance[start.0][start.1][start.2.as_usize()] = 0;

    let mut next_attempts = BinaryHeap::new();
    next_attempts.push(Reverse((0usize, start)));

    while let Some(Reverse((distance, next_step))) = next_attempts.pop() {
        let node = &graph.nodes[next_step.0][next_step.1][next_step.2.as_usize()];

        for neighbor_index in 0..node.connections.len() {
            let neighbor = node.connections[neighbor_index];
            let weight = node.weights[neighbor_index];
            if weight == usize::MAX {
                // Shouldn't happen, just be sure
                continue;
            }
            if weight + distance < shortest_distance[neighbor.0][neighbor.1][neighbor.2.as_usize()]
            {
                shortest_distance[neighbor.0][neighbor.1][neighbor.2.as_usize()] =
                    weight + distance;
                next_attempts.push(Reverse((weight + distance, neighbor)));
            }
        }
    }

    shortest_distance
}

// Want to return a weight graph for the directions
fn construct_graph(recursive_room: &Grid, weight_map: &WeightMap) -> DistanceMatrix {
    let (num_rows, num_cols) = (recursive_room.len(), recursive_room[0].len());

    let possible_positions = vec![
        (0usize, num_cols / 2, Direction::North),
        (num_rows - 1, num_cols / 2, Direction::South),
        (num_rows / 2, num_cols - 1, Direction::East),
        (num_rows / 2, 0usize, Direction::West),
    ];

    // Construct RecursiveGraph using the recursive map and the calculated distances
    let mut graph = RecursiveGraph::new(num_rows, num_cols);
    for row_index in 0..num_rows {
        for col_index in 0..num_cols {
            let tile_room_name = recursive_room[row_index][col_index];
            let tile_room_weights = weight_map
                .get(&tile_room_name)
                .expect("Must have this room");
            if row_index > 0 {
                graph.add_edge(
                    (row_index - 1, col_index, Direction::South),
                    (row_index, col_index, Direction::North),
                    1,
                );
            }
            if col_index > 0 {
                graph.add_edge(
                    (row_index, col_index - 1, Direction::East),
                    (row_index, col_index, Direction::West),
                    1,
                );
            }
            for start_direction_index in 0..Direction::COUNT {
                for end_direction_index in (start_direction_index + 1)..Direction::COUNT {
                    let weight = tile_room_weights[start_direction_index][end_direction_index];
                    if let Some(weight) = weight {
                        graph.add_edge(
                            (
                                row_index,
                                col_index,
                                Direction::from_usize(start_direction_index),
                            ),
                            (
                                row_index,
                                col_index,
                                Direction::from_usize(end_direction_index),
                            ),
                            weight,
                        );
                    }
                }
            }
        }
    }

    let mut weights = [[None; Direction::COUNT]; Direction::COUNT];

    for starting_position in &possible_positions {
        let shortest_distances = dijkstras_algorithm(&graph, *starting_position);
        for ending_position in &possible_positions {
            if starting_position == ending_position {
                continue;
            }
            if shortest_distances[ending_position.0][ending_position.1]
                [ending_position.2.as_usize()]
                == usize::MAX
            {
                continue;
            }
            weights[starting_position.2.as_usize()][ending_position.2.as_usize()] = Some(
                shortest_distances[ending_position.0][ending_position.1]
                    [ending_position.2.as_usize()],
            );
        }
    }
    weights
}

fn main() -> std::io::Result<()> {
    let filepath = get_input_file()?;
    let raw_lines = read_from_file(&filepath)?;

    println!("Found {} lines", raw_lines.len());

    let rooms = Room::from_lines(raw_lines);

    let rooms = rooms
        .into_iter()
        .map(|room| (room.name, room))
        .collect::<RoomMap>();

    println!("--------------------------------------------------------------------------------");

    let mut weight_map: WeightMap = HashMap::new();

    for (room_name, room) in &rooms {
        weight_map.insert(*room_name, room.distances.clone());
    }

    for iteration in 0..9 {
        let mut next_weight_map = HashMap::new();
        for (room_name, room) in &rooms {
            let weights = construct_graph(&room.recursive, &weight_map);
            if *room_name == 'T' {
                println!(
                    "{iteration}: Best path: {}",
                    weights[Direction::West.as_usize()][Direction::East.as_usize()].unwrap()
                );
            }

            next_weight_map.insert(*room_name, weights);
        }
        weight_map = next_weight_map;
        println!(
            "--------------------------------------------------------------------------------"
        );
    }

    Ok(())
}
