use std::env;
use sudoku::Sudoku;

fn main() {
    let args: Vec<String> = env::args().collect();
    let path = &args[1];
    let mut b = Sudoku::load(path).unwrap();
    b.solve();
    println!("{}", b);
}
