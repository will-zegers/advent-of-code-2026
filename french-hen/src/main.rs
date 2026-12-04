use std::fs;
use std::process;

mod forest;
use forest::Forest;

fn main() {
    let file_path = "input.txt";
    let contents: String = fs::read_to_string(file_path)
        .expect("Unable to read file");

    assert_square_file(&contents);

    let forest = Forest::new(contents);
    let count = forest.count_squares();

    println!("{count}");
}

fn assert_square_file(contents: &String) {
    let row_count = contents.lines().count();
    let lines: Vec<String> = contents.lines().map(String::from).collect();
    for line in lines {
        if line.len() != row_count {
            println!("Non square input"); 
            process::exit(1);
        }
    }
}
