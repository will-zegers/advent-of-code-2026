use std::fs;

mod forest;
use forest::Forest;

fn main() {
    let file_path = "input.txt";
    let contents: String = fs::read_to_string(file_path)
        .expect("Unable to read file");

    debug_assert!(is_square_file(&contents));

    let forest = Forest::new(contents);
    let count = forest.count_squares();

    println!("{count}");
}

fn is_square_file(contents: &String) -> bool {
    let row_count = contents.lines().count();
    let lines: Vec<String> = contents.lines().map(String::from).collect();
    for line in lines {
        if line.len() != row_count {
            println!("Non square input"); 
            return false;
        }
    }

    true
}
