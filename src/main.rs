use std::io;
use std::path::PathBuf;

mod scanner;

fn main() {
    let mut input = String::new();
    println!(
        "What file path do you want to look duplicates for(enter absolute path of a directory): "
    );
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read line");

    let path: PathBuf = input.trim().into();
}
