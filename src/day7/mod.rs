use std::collections::{HashMap, HashSet};
use z3::{Solver, ast::Int};

#[derive(Clone, Debug, PartialEq, Hash, Eq)]
struct Point {
    x: i32,
    y: i32,
}

#[derive(Clone, Debug)]
enum PositionCertainty {
    // Exact position is known
    LocatedAt(Point),
    // Only position relative to other label is known
    LocatedFrom { pos: Point, other: String },
    BetweenOthers { first: String, other: String },
}

fn get_pos(positions: &mut HashMap<String, PositionCertainty>, target: &str) -> Option<Point> {
    let target_pos = match positions.get(target)?.clone() {
        PositionCertainty::LocatedAt(coords) => coords,

        PositionCertainty::BetweenOthers { first, other } => {
            let first = get_pos(positions, &first)?;
            let second = get_pos(positions, &other)?;

            let this_pos = Point {
                x: (first.x + second.x) / 2,
                y: (first.y + second.y) / 2,
            };

            positions.insert(
                target.to_string(),
                PositionCertainty::LocatedAt(this_pos.clone()),
            );
            this_pos
        }
        PositionCertainty::LocatedFrom { pos, other } => {
            let other = get_pos(positions, &other.to_string())?;
            let this_pos = Point {
                x: pos.x + other.x,
                y: pos.y + other.y,
            };
            positions.insert(
                target.to_string(),
                PositionCertainty::LocatedAt(this_pos.clone()),
            );
            this_pos
        }
    };

    // Shut up, compiler!
    Some(target_pos)
}

pub fn solve() {
    let input = std::fs::read_to_string("./src/day7/input.txt").unwrap();

    let mut positions: HashMap<String, PositionCertainty> = HashMap::new();

    for line in input.lines() {
        let (label, information) = line.split_once(" ").unwrap();
        let tokens: Vec<&str> = information.split(" ").collect();

        if information.contains("is at") {
            // Direct location known
            let (x_str, y_str) = tokens[2].split_once(",").unwrap();
            let pos = Point {
                x: x_str.parse().unwrap(),
                y: y_str.parse().unwrap(),
            };
            positions.insert(label.to_string(), PositionCertainty::LocatedAt(pos));
        } else if information.contains("is between") {
            // Halfway location known
            let first = tokens[2].to_string();
            let other = tokens[4].to_string();

            positions.insert(
                label.to_string(),
                PositionCertainty::BetweenOthers { first, other },
            );
        } else if information.contains("from") {
            // Location from another point is known
            let (x_str, y_str) = tokens[1].split_once(",").unwrap();
            let pos = Point {
                x: x_str.parse().unwrap(),
                y: y_str.parse().unwrap(),
            };
            let other = tokens[3].to_string();

            positions.insert(
                label.to_string(),
                PositionCertainty::LocatedFrom { pos, other },
            );
        }
    }

    println!("SHOVEL pos: {:?}", get_pos(&mut positions, "SHOVEL"));

    //println!("{positions:?}");
}

pub fn solve2() {
    let input = std::fs::read_to_string("./src/day7/input.txt").unwrap();

    let mut positions: HashMap<String, PositionCertainty> = HashMap::new();

    // Going to try solving this another time using z3
    let solver = Solver::new();

    for line in input.lines() {
        let (label, information) = line.split_once(" ").unwrap();
        let tokens: Vec<&str> = information.split(" ").collect();

        if information.contains("is at") {
            // Direct location known
            let (x_str, y_str) = tokens[2].split_once(",").unwrap();
            let pos = Point {
                x: x_str.parse().unwrap(),
                y: y_str.parse().unwrap(),
            };
            positions.insert(label.to_string(), PositionCertainty::LocatedAt(pos));
        } else if information.contains("is between") {
            // Halfway location known
            let first = tokens[2].to_string();
            let other = tokens[4].to_string();

            positions.insert(
                label.to_string(),
                PositionCertainty::BetweenOthers { first, other },
            );
        } else if information.contains("from") {
            // Location from another point is known
            let (x_str, y_str) = tokens[1].split_once(",").unwrap();
            let pos = Point {
                x: x_str.parse().unwrap(),
                y: y_str.parse().unwrap(),
            };
            let other = tokens[3].to_string();

            positions.insert(
                label.to_string(),
                PositionCertainty::LocatedFrom { pos, other },
            );
        }
    }

    // Force position resolution of all labels
    for (label, pos) in positions.clone() {
        get_pos(&mut positions, &label);
    }

    let known_positions: Vec<_> = positions
        .iter()
        .filter(|p| match p {
            (_, PositionCertainty::LocatedAt(_)) => true,
            _ => false,
        })
        .collect();

    let mut grid: HashSet<Point> = HashSet::new();

    for (_, pos) in known_positions {
        let coords = match pos {
            PositionCertainty::LocatedAt(point) => point,
            _ => panic!("Some fucky shit happened"),
        };
        grid.insert(coords.clone());
    }
    let min_x = grid.iter().map(|p| p.x).min().unwrap();
    let max_x = grid.iter().map(|p| p.x).max().unwrap();

    let min_y = grid.iter().map(|p| p.y).min().unwrap();
    let max_y = grid.iter().map(|p| p.y).max().unwrap();

    // Go over the entire grid to check for X shapes
    for y in 0..max_y - min_y {
        for x in 0..max_x - min_x {}
    }
}
