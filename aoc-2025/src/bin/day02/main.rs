fn main() {
    let input = include_str!("input.txt");
    let output_part_1 = part_1(input);
    println!("Part 1 output is {:?}", output_part_1);
    let output_part_2 = part_2(input);
    println!("Part 2 output is {:?}", output_part_2);
}

struct Range {
    start: usize,
    end: usize,
}

impl TryFrom<&str> for Range {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let parts: Vec<usize> = value
            .split('-')
            .map(str::parse)
            .collect::<Result<Vec<_>, _>>()
            .map_err(|_| "invalid range")?;

        match parts.as_slice() {
            [start, end] => Ok(Range {
                start: *start,
                end: *end,
            }),
            _ => Err("invalid range"),
        }
    }
}

fn is_invalid_v2(id: usize) -> bool {
    let chars: Vec<char> = id.to_string().chars().collect();
    let num_digits = chars.len();
    for divisor in 1..=(num_digits / 2) {
        if num_digits % divisor != 0 {
            continue;
        }

        let all_equal = chars
            .chunks_exact(divisor)
            .map(|c| c.to_vec())
            .collect::<Vec<_>>()
            .windows(2)
            .all(|c| c[0] == c[1]);

        if all_equal {
            return true;
        }
    }
    false
}

fn get_invalid_ids_v2(range: Range) -> Vec<usize> {
    let mut invalid_ranges = vec![];
    for id in range.start..=range.end {
        if is_invalid_v2(id) {
            invalid_ranges.push(id);
        }
    }
    invalid_ranges
}
fn is_invalid_v1(id: usize) -> bool {
    let chars: Vec<char> = id.to_string().chars().collect();
    if chars.len() % 2 != 0 {
        return false;
    }
    let mid_index = chars.len() / 2;
    let first_half = chars[0..mid_index].to_vec();
    let last_half = chars[mid_index..].to_vec();
    first_half == last_half
}

fn get_invalid_ids_v1(range: Range) -> Vec<usize> {
    let mut invalid_ranges = vec![];
    for id in range.start..=range.end {
        if is_invalid_v1(id) {
            invalid_ranges.push(id);
        }
    }
    invalid_ranges
}

fn part_1(input: &str) -> Result<usize, &'static str> {
    let ranges = input.split(',').map(|s| s.trim()).map(Range::try_from);

    let mut invalid_id_sum: usize = 0;
    for range in ranges {
        let s: usize = get_invalid_ids_v1(range?).iter().sum();
        invalid_id_sum += s;
    }

    Ok(invalid_id_sum)
}

fn part_2(input: &str) -> Result<usize, &'static str> {
    let ranges = input.split(',').map(|s| s.trim()).map(Range::try_from);

    let mut invalid_id_sum: usize = 0;
    for range in ranges {
        let s: usize = get_invalid_ids_v2(range?).iter().sum();
        invalid_id_sum += s;
    }

    Ok(invalid_id_sum)
}
