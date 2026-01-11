use clap::Parser;
use std::fs::read_to_string;

#[derive(Parser, Default, Debug)]
struct Arguments {
    filename: String,
}

pub fn read_lines(filename: &str) -> Vec<String> {
    let mut result: Vec<String> = Vec::new();

    let file = read_to_string(filename);

    let file_content = match file {
        Ok(content) => content,
        Err(_) => panic!("Failed to open file"),
    };

    for line in file_content.lines() {
        result.push(line.to_string());
    }

    result
}

pub fn read_values(filename: &str, separator: &str) -> Vec<String> {
    let file = read_to_string(filename);

    let file_content = match file {
        Ok(content) => content,
        Err(_) => panic!("Failed to open file"),
    };

    file_content
        .split(separator)
        .map(|x| x.to_string())
        .collect()
}

pub fn get_input_file_name() -> String {
    let args = Arguments::parse();
    let mut absolute_path = std::env::current_dir().unwrap();
    absolute_path.push(args.filename);
    absolute_path.display().to_string()
}
