use std::fmt;
use std::fs::File;
use std::io::BufReader;
use std::io::prelude::*;

/// A struct representing a sudoku board.
pub struct Sudoku {
    board: [[u8; 9]; 9],
}

impl Sudoku {
    /// Load a sudoku board from a file
    pub fn load(file: &str) -> std::io::Result<Self> {
        let mut board = Sudoku {board: [[0; 9]; 9]};
        let f = File::open(file)?;
        let reader = BufReader::new(f);
        let mut i = 0;
        for line in reader.lines() {
            let mut j = 0;
            let real_line = line?;
            for c in real_line.chars() {
                if c == ' ' {
                    board.board[i][j] = 0;
                } else {
                    let val = c as u8 - '0' as u8;
                    board.board[i][j] = val;
                }
                j += 1;
            }
            i += 1;
        }
        Ok(board)
    }

    /// Solve the sudoku board (in-place)
    pub fn solve(&mut self) { 
        self.solve_helper();
    }

    /// Returns the possible values that are valid at a certain row and col
    fn get_possible(&self, i: usize, j: usize) -> Vec<u8> {
        let mut possible = vec![];
        for x in 1 ..= 9 {
            let mut contains = false;
            for idx in 0 .. 9 {
                if self.board[idx][j] == x || self.board[i][idx] == x || 
                   self.board[i/3 * 3 + idx / 3][j/3 * 3 + idx % 3] == x{
                    contains = true;
                }
            }
            if !contains {
                possible.push(x);
            }
        }
        possible
    }

    /// Helper for the solve function
    fn solve_helper(&mut self) -> bool{
        let mut r = 10;
        let mut c = 10;
        for i in 0 .. 9 {
            for j in 0 .. 9 {
                if self.board[i][j] == 0 {
                    r = i;
                    c = j;
                }
            }
        }
        if r == 10 {
            return true;
        }
        let possible = self.get_possible(r, c);
        if possible.len() == 0 {
            return false;
        }
        for val in possible.iter() {
            self.board[r][c] = *val;
            let success = self.solve_helper();
            if success {
                return true;
            }
        }
        self.board[r][c] = 0;
        return false;
    }
}

impl fmt::Display for Sudoku {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "+-------+-------+-------+")?;
        for (i, rowchunk) in self.board.chunks(3).enumerate() {
            for row in rowchunk.iter() {
                for block in row.chunks(3) {
                    write!(f, "| ")?;
                    for &num in block.iter() {
                        if num == 0 {
                            write!(f, "  ")?;
                        } else {
                            write!(f, "{} ", num)?;
                        }
                    }
                }
                writeln!(f, "|")?;
            }
            if i != 2 {
                writeln!(f, "+-------+-------+-------+")?;
            }
        }
        write!(f, "+-------+-------+-------+")
    }
}
