use std::collections::HashMap;

fn main() {
    let input = include_str!("input.txt");
    let output_part_1 = part_1(input);
    println!("Part 1 output is {:?}", output_part_1);
    let output_part_2 = part_2(input);
    println!("Part 2 output is {:?}", output_part_2);
}

enum Color {}

fn part_1(input: &str) -> Result<usize, &'static str> {
    // roygbv
    // r -> 0
    // o -> 1
    // y -> 2
    // g -> 3
    // b -> 4
    // v -> 5
    // distance is end_value - start_value
    // except when equal, where distance is 6
    let waypoint_distances =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let total_traveled = input
        .trim()
        .chars()
        .fold(Ok((0, 'r')), |acc, next_waypoint| {
            let (distance_so_far, position) = acc?;
            let distance_traveled = if position == next_waypoint {
                6
            } else {
                let position_val = *waypoint_distances.get(&position).ok_or("nope")?;
                let mut next_val = *waypoint_distances.get(&next_waypoint).ok_or("nope")?;
                if next_val < position_val {
                    next_val += 6;
                };
                next_val - position_val
            };
            Ok((distance_so_far + distance_traveled, next_waypoint))
        })?
        .0;

    Ok(total_traveled)
}

fn part_2(input: &str) -> Result<usize, &'static str> {
    let waypoint_distances =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let color_counter = input
        .trim()
        .chars()
        .fold(HashMap::new(), |mut color_counter, color| {
            *color_counter.entry(color).or_insert(0) += 1;
            color_counter
        });
    // order should be
    // all r, all v, all b, all g, all y all o
    // to maximize distances
    let updated_program = "r".repeat(*color_counter.get(&'r').ok_or("expected r")?)
        + &"v".repeat(*color_counter.get(&'v').unwrap_or(&0))
        + &"b".repeat(*color_counter.get(&'b').unwrap_or(&0))
        + &"g".repeat(*color_counter.get(&'g').unwrap_or(&0))
        + &"y".repeat(*color_counter.get(&'y').unwrap_or(&0))
        + &"o".repeat(*color_counter.get(&'o').unwrap_or(&0));
    let total_traveled = updated_program
        .chars()
        .fold(Ok((0, 'r')), |acc, next_waypoint| {
            let (distance_so_far, position) = acc?;
            let distance_traveled = if position == next_waypoint {
                6
            } else {
                let position_val = *waypoint_distances.get(&position).ok_or("nope")?;
                let mut next_val = *waypoint_distances.get(&next_waypoint).ok_or("nope")?;
                if next_val < position_val {
                    next_val += 6;
                };
                next_val - position_val
            };
            Ok((distance_so_far + distance_traveled, next_waypoint))
        })?
        .0;

    Ok(total_traveled)
}
