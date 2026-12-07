use std::collections::{HashMap, HashSet, VecDeque};

#[derive(Debug)]
struct Node {
    id: u32,
    adjacent: Vec<u32>,
}
impl Node {
    fn new(id: u32) -> Node {
        Node {
            id,
            adjacent: Vec::new(),
        }
    }
}

#[derive(Debug)]
struct Graph {
    // Guarantee only one node can exist per ID
    nodes: HashMap<u32, Node>,
}
impl Graph {
    fn new() -> Graph {
        Graph {
            nodes: HashMap::new(),
        }
    }

    fn add_connection(&mut self, first_id: u32, other_id: u32) {
        let mut first = self.nodes.entry(first_id).or_insert(Node::new(first_id));
        first.adjacent.push(other_id);

        let mut second = self.nodes.entry(other_id).or_insert(Node::new(other_id));
        second.adjacent.push(first_id);
    }
}

// Find the distance to all other nodes from the start
fn bfs(graph: &Graph, start: u32) -> HashMap<u32, u32> {
    let mut distances: HashMap<u32, u32> = HashMap::new();

    // bfs stuff
    let mut queue: VecDeque<u32> = VecDeque::new();

    queue.push_front(start);
    // Distances is used both to keep track of distances to other nodes and as a 'visited' store
    distances.insert(start, 0);

    // BFS:
    // pop value from the queue
    // Ignore it if visited
    // otherwise, add to visited (rust can do this and prior step in one go)
    // all all neighbours (adjacents) to queue

    while let Some(node_id) = queue.pop_front() {
        let this_distance = distances[&node_id];

        for other_node in graph.nodes[&node_id].adjacent.iter() {
            if distances.contains_key(other_node) {
                continue;
            }

            distances.entry(*other_node).or_insert(this_distance + 1);
            queue.push_back(*other_node);
        }
    }

    distances
}

pub fn solve() {
    let input = std::fs::read_to_string("./src/day6/input.txt").unwrap();

    // Construct graph
    let mut graph = Graph::new();

    input.lines().for_each(|line| {
        let (id_str, others) = line.split_once("-").unwrap();
        let first_id = id_str.parse::<u32>().unwrap();

        // Add adjacent node IDs
        others
            .split(",")
            .for_each(|x| graph.add_connection(first_id, x.parse::<u32>().unwrap()));
    });

    // Finding the middle node works by finding the node with the smallest distance to every other node
    let middle = graph
        .nodes
        .values()
        .map(|node| {
            let dist: u32 = bfs(&graph, node.id).values().sum();
            (node.id, dist)
        })
        .min_by(|a, b| a.1.cmp(&b.1))
        .unwrap();

    // Output the middle node
    println!("{}", middle.0);
}

pub fn solve2() {
    // working on rewriting solution currently

    let input = std::fs::read_to_string("./src/day6/input.txt").unwrap();

    // Construct graph
    let mut graph = Graph::new();

    input.lines().for_each(|line| {
        let (id_str, others) = line.split_once("-").unwrap();
        let first_id = id_str.parse::<u32>().unwrap();

        // Add adjacent node IDs
        others
            .split(",")
            .for_each(|x| graph.add_connection(first_id, x.parse::<u32>().unwrap()));
    });
}