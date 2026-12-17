#[path = "../src/lib.rs"]
mod sudoku;

use std::cell::RefCell;

thread_local! {
    static GRID: RefCell<[u8; 81]> = RefCell::new([0; 81]);
}

#[no_mangle]
pub extern "C" fn grid_pointer() -> *mut u8 {
    GRID.with(|grid| grid.borrow_mut().as_mut_ptr())
}

#[no_mangle]
pub extern "C" fn solve_grid() -> u32 {
    GRID.with(|grid| {
        let mut grid = grid.borrow_mut();
        let mut input = [b'\n'; 90];
        for row in 0..9 {
            for col in 0..9 {
                let digit = grid[row * 9 + col];
                if digit > 9 {
                    return 1;
                }
                input[row * 10 + col] = b'0' + digit;
            }
        }
        let Ok(mut board) = sudoku::Sudoku::read(&input[..]) else { return 1 };
        if !board.solve() {
            return 2;
        }
        for row in 0..9 {
            grid[row * 9..row * 9 + 9].copy_from_slice(board.row(row));
        }
        0
    })
}
