use std::env;
use sudoku::Sudoku;

fn main() -> Result<(), String> {
    let path = env::args().nth(1).ok_or("Usage: sudoku BOARD_FILE")?;
    let mut board = Sudoku::load(&path).map_err(|err| format!("Could not load board: {err}"))?;
    if !board.solve() {
        return Err("The board has no solution.".into());
    }
    println!("{board}");
    Ok(())
}
