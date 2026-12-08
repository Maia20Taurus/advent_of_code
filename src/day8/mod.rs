const SEED: &str = "mvgwqphb";
const PASSWORD_START: usize = 1350;
const PASSWORD_LENGTH: usize = 16;

pub fn solve() {
    let total_password_length = PASSWORD_START + PASSWORD_LENGTH;

    let mut password_pool = String::from(SEED);

    let mut n = 0;
    while password_pool.len() < total_password_length {
        let addition = &password_pool[n..=n+n].chars().rev().collect::<String>();
        password_pool.push_str(addition);

        n += 1;
    }

    let password = &password_pool[PASSWORD_START-1..PASSWORD_START-1+PASSWORD_LENGTH];
    println!("{}", password);
}

const PASSWORD_START_2: usize = 100_000_000_001_350;

/// Get the char in the password pool at the `target` index
fn find_char_from_pool_index(target: usize) -> char {
    let seed_len = SEED.len();

    let mut target_index = target;
    let mut iteration_counter: usize;
    while target_index > seed_len {
        let numerator = (1 + seed_len*(target_index-seed_len)) as f64;
        iteration_counter = ((numerator.sqrt()-1.0)/2.0) as usize;

        if (iteration_counter*(iteration_counter+1)/2) < target_index-seed_len {
            iteration_counter += 1;
        }

        let previous_string_length = 8 + (iteration_counter*(iteration_counter-1)/2);
        // This index is relative to the start of the character's appended section
        let relative_target_index = target_index - previous_string_length;

        target_index = 2*iteration_counter - relative_target_index;
    }

    SEED.chars().nth(target_index-1).unwrap()
}

pub fn solve2() {

    // The length of the password 'pool' (my nomenclature for the result of the string extension algorithm)
    // is exactly S + N(N+1)/2, where S is the length of the seed, and N is the number of times that the
    // extension algorithm was applied.
    // It's possible to find a password without actually generating the password pool by working backwards
    // from a known index, by finding how many iterations would have to be applied to reach that index.
    
    let mut result = String::new();
    // Could have done this using an iterator but cba
    for i in PASSWORD_START_2..PASSWORD_START_2+PASSWORD_LENGTH {
        result.push(find_char_from_pool_index(i));
    }
    println!("{result}");
}