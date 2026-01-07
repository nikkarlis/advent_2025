use advent_2025::get_input_file_name;
use advent_2025::read_lines;
use std::fmt;

#[derive(Debug)]
enum Rotation {
    LEFT(usize),
    RIGHT(usize),
}

impl fmt::Display for Rotation {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match &self {
            Rotation::LEFT(x) => write!(f, "Type: LEFT, Distance: {x}"),
            Rotation::RIGHT(y) => write!(f, "Type: RIGHT, Distance: {y}"),
        }
    }
}

fn main() {
    let input: Vec<String> = {
        let filename = get_input_file_name();

        read_lines(&filename)
    };

    let rotations: Vec<Rotation> = input
        .iter()
        .map(|line| match &line[..1] {
            "L" => Rotation::LEFT(line[1..].parse::<usize>().unwrap()),
            "R" => Rotation::RIGHT(line[1..].parse::<usize>().unwrap()),
            _default => panic!("UNKNOWN"),
        })
        .collect();

    let mut zeros_sum = 0;
    let mut current_position: isize = 50;

    for rotation in rotations {
        let old_position = current_position;

        let (direction, distance) = match rotation {
            Rotation::LEFT(x) => (-1, x),
            Rotation::RIGHT(y) => (1, y),
        };

        for _ in 0..distance {
            current_position = (current_position + direction + 100) % 100;
            if current_position == 0 {
                zeros_sum += 1;
            }
        }

        println!("Old position: {}", old_position);
        println!("{rotation}");
        println!("Current position: {}", current_position);
        println!("{}", "-".repeat(20));
    }

    println!("Number of times we passed at 0: {}", zeros_sum);
}
