use advent_2025::get_input_file_name;
use advent_2025::read_lines;

enum Rotation {
    LEFT(usize),
    RIGHT(usize),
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
        match rotation {
            Rotation::LEFT(x) => {
                current_position = (current_position - (x as isize)) % 100;
                if current_position < 0 {
                    current_position = 100 + current_position;
                }

                if current_position == 0 {
                    zeros_sum = zeros_sum + 1;
                }
            }
            Rotation::RIGHT(y) => {
                current_position = (current_position + (y as isize)) % 100;
                if current_position < 0 {
                    current_position = 100 + current_position;
                }

                if current_position == 0 {
                    zeros_sum = zeros_sum + 1;
                }
            }
        }
    }

    println!("Number of times we landed at 0: {}", zeros_sum);
}
