use std::collections::{HashMap, VecDeque};

#[derive(Debug)]
struct GraphPointer {
    this_id: u32,
    connected_ids: Vec<u32>,
}
impl GraphPointer {
    fn new(id: u32) -> GraphPointer {
        GraphPointer {
            this_id: id,
            connected_ids: Vec::new(),
        }
    }
}

struct Graph {
    nodes: HashMap<u32, GraphPointer>
}
impl Graph {
    fn node_entry(&mut self, id: u32) -> &mut GraphPointer {
        self.nodes.entry(id).or_insert(GraphPointer::new(id))
    }

    fn add_connection(&mut self, id: u32, other_id: u32) {
        let pointer1 = self.node_entry(id);
        pointer1.connected_ids.push(other_id);

        let pointer2 = self.node_entry(other_id);
        pointer2.connected_ids.push(id);
    }
}

fn load_connection(data: &str, graph: &mut Graph) {
    let values = data.split("-").collect::<Vec<&str>>();
    let connections = values[1].split(",").collect::<Vec<&str>>();

    let first_id = values[0].parse::<u32>().unwrap();

    connections.iter().for_each(|c| {
        let other_id = c.parse::<u32>().unwrap();
        graph.add_connection(first_id, other_id);
    });
}

pub fn solve() {
    let mut graph = Graph {nodes: HashMap::new()};

    let input = std::fs::read_to_string("./src/day6/input.txt").unwrap();
    input.lines().for_each(|x| load_connection(x, &mut graph));

    println!("{:?}", graph.nodes);
}
