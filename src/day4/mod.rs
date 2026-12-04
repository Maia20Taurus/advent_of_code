use itertools::Itertools;
use std::collections::HashSet;

/// Repeat the sequence until the desired length is reached
/// Returns the barcode and the number of instructions
fn print_barcode(sequence: &str, length: usize) -> (String, usize) {
    (
        sequence.chars().cycle().take(length).collect::<String>(),
        sequence.len(),
    )
}

/// Return true if the barcodes match at every position that isn't a '?'
fn match_barcodes(first: &str, other: &str) -> bool {
    let matches = first
        .chars()
        .zip(other.chars())
        .filter(|(a, b)| {
            if *a == '?' || *b == '?' {
                return true;
            } else if *a == *b {
                return true;
            } else {
                return false;
            }
        })
        .count();

    first.len() == matches
}

/// Takes a damaged barcode and returns the number of instructions needed to repair it
fn fill_barcode(incomplete_code: &str) -> usize {
    let barcode_characters: String = incomplete_code.chars().filter(|c| *c != '?').collect();

    // Instruction length in this case is simply 1 for any of the colours repeated len times
    if barcode_characters.len() < 2 {
        return 1;
    }

    let unique_characters: HashSet<char> = barcode_characters.chars().collect();

    for sequence_len in 1..=incomplete_code.len() {
        println!(
            "sequence_len: {sequence_len} out of {}",
            incomplete_code.len()
        );
        for sequence in (0..sequence_len)
            .map(|_| unique_characters.iter())
            .multi_cartesian_product()
        {
            let (candidate_barcode, _) = print_barcode(
                &sequence.iter().copied().collect::<String>(),
                incomplete_code.len(),
            );

            if match_barcodes(&candidate_barcode, incomplete_code) {
                return sequence_len;
            }
        }
    }

    0
}

pub fn solve() {
    let barcodes = std::fs::read_to_string("./src/day4/input.txt").unwrap();
    let instructions_total: usize = barcodes.lines().map(|b| fill_barcode(b)).sum();

    println!("{instructions_total}");

    // A barcode may look like "??bg?v??"
    // The task is to figure out the most efficient way to print this barcode
    // e.g. using "bvbg"
    // Some cases will be like "???" which is just one instruction
}

/// Uses a better algorithm
/// Rather than necessarily finding the matching sequence, we only need to know
/// the size of the sequence (or instructions) required to stop conflicting the damaged barcode
pub fn fill_barcode_2(incomplete_code: &str) -> usize {
    let chars: Vec<char> = incomplete_code.chars().collect();

    for period in 1..=incomplete_code.len() {
        let mut sequence: Vec<Option<char>> = vec![None; period];
        let mut valid = true;

        for (i, c) in chars.iter().enumerate() {
            if *c == '?' {
                continue;
            }

            let slot = &mut sequence[i % period];

            match slot {
                Some(value) => {
                    // A conflict is found so we skip this period
                    if value != c {
                        valid = false;
                        break;
                    }
                }
                None => *slot = Some(*c),
            }
        }

        if valid {
            return period;
        }
    }

    0
}

pub fn solve2() {
    let barcode = std::fs::read_to_string("./src/day4/input.txt")
        .unwrap()
        .replace("\n", "");
    println!("{}", fill_barcode_2(&barcode));
}
