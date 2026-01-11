use advent_2025::get_input_file_name;
use advent_2025::read_values;

fn main() {
    let input: Vec<String> = {
        let filename = get_input_file_name();

        read_values(&filename, ",")
    };

    let mut sum = 0;

    for one_input in input {
        let (start, end): (i64, i64) = one_input
            .split_once("-")
            .map(|(x, y)| {
                (
                    x.trim().parse::<i64>().unwrap(),
                    y.trim().parse::<i64>().unwrap(),
                )
            })
            .unwrap();
        for number in start..=end {
            let test = number.to_string();
            let length = test.len();

            if length < 2 {
                continue;
            }

            let mut should_add = false;

            for i in 1..=length / 2 {
                let chunks: Vec<String> = test
                    .as_bytes()
                    .chunks_exact(i)
                    .map(|c| std::str::from_utf8(c).unwrap().to_string())
                    .collect();

                if chunks.len() * i < length {
                    continue;
                }

                let first = chunks.first().unwrap();

                if chunks.iter().all(|x| x == first) {
                    should_add = true;
                }
            }

            if should_add {
                println!("{number}");
                sum = sum + number;
            }
        }
    }
    println!("{sum}");
}
