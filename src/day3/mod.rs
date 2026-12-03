use itertools::Itertools;

#[derive(Debug)]
struct GridPointer {
    x: usize,
    y: usize,
}

/// Check if a square exists from the GridPointer of two known trees
fn check_square_exists(first: GridPointer, second: GridPointer, grid: &Vec<&str>) -> bool {
    let tree_distance = second.x - first.x;

    let third = GridPointer {
        x: first.x,
        y: first.y + tree_distance,
    };
    let fourth = GridPointer {
        x: first.x + tree_distance,
        y: first.y + tree_distance,
    };

    let third_row_opt = grid.get(third.y);
    let fourth_row_opt = grid.get(fourth.y);

    match (third_row_opt, fourth_row_opt) {
        (Some(third_row), Some(fourth_row)) => {
            let mut third_row_chars = third_row.chars();
            let mut fourth_row_chars = fourth_row.chars();

            let third_tree_maybe = third_row_chars.nth(third.x);
            let fourth_tree_maybe = fourth_row_chars.nth(fourth.x);

            match (third_tree_maybe, fourth_tree_maybe) {
                (Some('#'), Some('#')) => return true,
                _ => return false,
            }
        }
        _ => return false,
    }
}

pub fn solve() {
    let input = std::fs::read_to_string("./src/day3/input.txt").unwrap();
    let grid = input.split("\n").collect::<Vec<&str>>();

    let mut square_count = 0;

    for (column, row) in grid.iter().enumerate() {
        let mut tree_indexes: Vec<usize> = Vec::new();
        for (i, column) in row.chars().enumerate() {
            if column == '#' {
                tree_indexes.push(i);
            }
        }

        let tree_index_combinations = tree_indexes.iter().combinations(2);
        tree_index_combinations.for_each(|s| {
            let first = GridPointer {
                x: *s[0],
                y: column,
            };
            let second = GridPointer {
                x: *s[1],
                y: column,
            };

            if check_square_exists(first, second, &grid) {
                square_count += 1;
            }
        });
    }

    println!("{square_count}");
}

/// Check if a square exists from the GridPointer of two known trees, accounting for rotation
fn check_square_exists_2(first: &GridPointer, second: &GridPointer, grid: &Vec<&str>) -> bool {
    // Reduce duplication by only considering a particular orientation of each square
    if first.x >= second.x {
        return false;
    }

    let dx = second.x as isize - first.x as isize;
    let dy = second.y as isize - first.y as isize;

    // Rotate the vector 90 degrees counterclockwise
    let px = -dy;
    let py = dx;

    let third = GridPointer {
        x: (first.x as isize + px) as usize,
        y: (first.y as isize + py) as usize,
    };

    let fourth = GridPointer {
        x: (second.x as isize + px) as usize,
        y: (second.y as isize + py) as usize,
    };

    let third_row_opt = grid.get(third.y);
    let fourth_row_opt = grid.get(fourth.y);

    match (third_row_opt, fourth_row_opt) {
        (Some(third_row), Some(fourth_row)) => {
            let mut third_row_chars = third_row.chars();
            let mut fourth_row_chars = fourth_row.chars();

            let third_tree_maybe = third_row_chars.nth(third.x);
            let fourth_tree_maybe = fourth_row_chars.nth(fourth.x);

            match (third_tree_maybe, fourth_tree_maybe) {
                (Some('#'), Some('#')) => return true,
                _ => return false,
            }
        }
        _ => return false,
    }
}

pub fn solve2() {
    // The second one needs to account for rotating squares :pensive:
    // Find the x and y difference between the two trees in question
    // Swapping the x and y values should achieve the 'rotation' (?)
    // Then I can check as I did before

    // Like before, I'll gather the indexes of all the trees, though without considering each row this time
    // Then I get each combination of 2. To remove duplicates, I only consider combinations where
    // the second GridPointer is to the right of the first GridPointer.
    // Moreover, I only check the 'third' and 'fourth' positions below the first and second

    let input = std::fs::read_to_string("./src/day3/input.txt").unwrap();
    let grid = input.split("\n").collect::<Vec<&str>>();

    // Gather all the tree positions
    let mut tree_positions: Vec<GridPointer> = Vec::new();
    for (column_i, row) in grid.iter().enumerate() {
        for (row_i, column) in row.chars().enumerate() {
            if column == '#' {
                tree_positions.push(GridPointer {
                    x: row_i,
                    y: column_i,
                });
            }
        }
    }

    let tree_index_combinations = tree_positions.iter().combinations(2);
    let square_count = tree_index_combinations
        .filter(|x| {
            let first = x[0];
            let second = x[1];

            check_square_exists_2(first, second, &grid)
        })
        .count();

    println!("{square_count}");
}
