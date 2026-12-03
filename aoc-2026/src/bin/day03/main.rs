use std::collections::BTreeSet;

fn main() {
    let input = include_str!("input.txt");
    let output_part_1 = part_1(input);
    println!("Part 1 output is {:?}", output_part_1);
    let output_part_2 = part_2(input);
    println!("Part 2 output is {:?}", output_part_2);
}

fn part_1(input: &str) -> Result<usize, &'static str> {
    let grid: Vec<BTreeSet<usize>> = input
        .trim()
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            // get the indices of all trees in this line
            l.chars()
                .enumerate()
                .filter_map(|(index, point)| (point == '#').then_some(index))
                .collect()
        })
        .collect();
    let height = grid.len();
    let mut square_counter = 0;

    // for each tree
    // - look at all threes to the right
    // - for each, check if there's
    //   1. one below original tree at same distance
    //   2. one below second tree at same distance
    for (row, tree_positions) in grid.iter().enumerate() {
        for (tree_index_in_row, tree) in tree_positions.iter().enumerate() {
            // check if this is the upper left corner of any squares
            for next_tree in tree_positions.iter().skip(tree_index_in_row + 1) {
                let horizontal_distance = next_tree - tree;
                // are trees closing the square below?
                let bottom_row = row + horizontal_distance;
                if bottom_row >= height {
                    continue;
                }
                if grid[bottom_row].contains(tree) && grid[bottom_row].contains(next_tree) {
                    square_counter += 1;
                }
            }
        }
    }
    Ok(square_counter)
}

fn part_2(input: &str) -> Result<usize, &'static str> {
    let grid: Vec<BTreeSet<usize>> = input
        .trim()
        .lines()
        .map(|l| l.trim())
        .filter(|l| !l.is_empty())
        .map(|l| {
            // get the indices of all trees in this line
            l.chars()
                .enumerate()
                .filter_map(|(index, point)| (point == '#').then_some(index))
                .collect()
        })
        .collect();
    let height = grid.len();
    let mut square_counter = 0;

    for (tree_row, tree_positions) in grid.iter().enumerate() {
        for tree_col in tree_positions.iter() {
            // all potential upper right corners are positions where both
            //   - candidate_col > col
            //   - candidate_row > tree_row
            let min_col = tree_col + 1;
            let min_row = tree_row;

            for (next_tree_row, next_tree) in grid.iter().enumerate().skip(min_row) {
                for next_tree_col in next_tree.iter().skip_while(|&&c| c < min_col) {
                    // check if tree and next tree form the top of a square
                    let col_diff = next_tree_col - tree_col;
                    let row_diff = next_tree_row - tree_row;

                    let bottom_left_row = tree_row + col_diff;
                    let bottom_left_col = tree_col.checked_sub(row_diff);

                    let bottom_right_row = next_tree_row + col_diff;
                    let bottom_right_col = next_tree_col.checked_sub(row_diff);

                    if bottom_left_col.is_none()
                        || bottom_right_col.is_none()
                        || bottom_left_row >= height
                        || bottom_right_row >= height
                    {
                        continue;
                    }

                    if grid[bottom_left_row].contains(&bottom_left_col.unwrap())
                        && grid[bottom_right_row].contains(&bottom_right_col.unwrap())
                    {
                        square_counter += 1;
                    }
                }
            }
        }
    }
    Ok(square_counter)
}
