use std::fs::read_to_string;
use std::collections::{HashMap, BTreeMap};

pub fn solve() {
    let mut values: HashMap<i32, i32> = HashMap::new();

    for line in read_to_string("./src/day1/input.txt").unwrap().lines() {
        let count = values.entry(line.parse::<i32>().unwrap()).or_insert(0);
        *count += 1;
    }

    let mut valTuples = values.iter().collect::<Vec<_>>();
    valTuples.sort_by_key(|entry| entry.1);
    println!("{valTuples:?}");
}
