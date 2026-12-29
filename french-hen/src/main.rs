use std::fs;

mod forest;
use forest::Forest;

mod square;

fn main() {
    let file_path = "input.txt";
    let contents: String = fs::read_to_string(file_path)
        .expect("Unable to read file");

    let forest = Forest::new(contents);

    let count = forest.count_squares(false);
    println!("{count}");

    let rotated_count = forest.count_squares(true);
    println!("{rotated_count}");
}
