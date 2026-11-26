fn main() {
    let input = include_str!("input.txt");
    let output_part_1 = part_1(input);
    println!("Part 1 output is {:?}", output_part_1);
    let output_part_2 = part_2(input);
    println!("Part 2 output is {:?}", output_part_2);
}

enum Rotation {
    Left(usize),
    Right(usize),
}

impl TryFrom<&str> for Rotation {
    type Error = &'static str;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        let mut chars = value.chars();
        let rotation = chars.next().map(|x| x.to_ascii_lowercase());
        let distance = chars
            .collect::<String>()
            .parse()
            .map_err(|_| "can't parse distance")?;

        match rotation {
            Some('r') => Ok(Rotation::Right(distance)),
            Some('l') => Ok(Rotation::Left(distance)),
            _ => Err("invalid rotation must be R or L"),
        }
    }
}

fn part_1(input: &str) -> Result<usize, &'static str> {
    let mut position = 50;
    let dial_size = 100;
    let rotations = input
        .lines()
        .map(Rotation::try_from)
        .collect::<Result<Vec<_>, _>>()?;
    let mut zero_counter = 0;
    for rotation in rotations {
        position = match rotation {
            // we want to substract d (we bound it with % dial_size, e.g. in case d > dial_size)
            // then we do (position + dial_size + change) % dial_size to ensure the result is always positive
            Rotation::Left(d) => (position + dial_size - (d % dial_size)) % dial_size,
            Rotation::Right(d) => (position + d) % dial_size,
        };
        if position == 0 {
            zero_counter += 1;
        }
    }
    Ok(zero_counter)
}

fn part_2(input: &str) -> Result<usize, &'static str> {
    let mut position = 50;
    let dial_size = 100;
    let rotations = input.lines().map(Rotation::try_from);
    let mut zero_pass_counter = 0;
    for rotation in rotations {
        let rotation = rotation?;
        (position, zero_pass_counter) = match rotation {
            Rotation::Left(d) => {
                // we count full rotations + whether the remainder does a new one
                // in the edge case where we start a 0, we dont add the later remainder
                let full_rotations = d / dial_size;
                let rest = d % dial_size;
                let zero_passes = if position != 0 && rest >= position {
                    full_rotations + 1
                } else {
                    full_rotations
                };
                let new_position = (position + dial_size - (d % dial_size)) % dial_size;
                (new_position, zero_pass_counter + zero_passes)
            }
            Rotation::Right(d) => (
                (position + d) % dial_size,
                zero_pass_counter + (position + d) / dial_size,
            ),
        };
    }
    Ok(zero_pass_counter)
}
