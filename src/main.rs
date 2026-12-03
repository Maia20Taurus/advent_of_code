use std::time::{SystemTime, UNIX_EPOCH};

mod day3;

fn main() {
    let start = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    day3::solve2();
    let end = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    println!("Execution time: {:?}", end-start);

}
