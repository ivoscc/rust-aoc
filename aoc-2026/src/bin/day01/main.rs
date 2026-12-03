use std::{cmp, collections::HashMap};

fn main() {
    let input = include_str!("input.txt");
    let output_part_1 = part_1(input);
    println!("Part 1 output is {:?}", output_part_1);
    let output_part_2 = part_2(input);
    println!("Part 2 output is {:?}", output_part_2);
}

fn part_1(input: &str) -> Result<usize, &'static str> {
    let mut counter: HashMap<&str, usize> = HashMap::new();
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .for_each(|id| {
            *counter.entry(id).or_insert(0) += 1;
        });

    let mut entries = counter.iter().collect::<Vec<_>>();
    entries.sort_by_key(|entry| cmp::Reverse(entry.1));
    let result: usize = entries
        .iter()
        .take(3)
        .map(|(k, _)| k.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "invalid ID")?
        .iter()
        .product();
    Ok(result)
}

fn part_2(input: &str) -> Result<usize, &'static str> {
    let mut counter: HashMap<&str, usize> = HashMap::new();
    input
        .lines()
        .filter(|l| !l.trim().is_empty())
        .for_each(|id| {
            *counter.entry(id).or_insert(0) += 1;
        });

    let mut entries = counter.iter().collect::<Vec<_>>();
    entries.sort_by_key(|entry| cmp::Reverse(entry.1));
    let result: usize = entries
        .iter()
        .rev()
        .take(3)
        .map(|(k, _)| k.parse::<usize>())
        .collect::<Result<Vec<_>, _>>()
        .map_err(|_| "invalid ID")?
        .iter()
        .product();
    Ok(result)
}
