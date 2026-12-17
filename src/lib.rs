use std::fmt;
use std::fs::File;
use std::io::prelude::*;
use std::io::BufReader;

/// A struct representing a sudoku board.
pub struct Sudoku {
    board: [[u8; 9]; 9],
}

impl Sudoku {
    /// Load a sudoku board from a file
    pub fn load(file: &str) -> std::io::Result<Self> {
        Self::read(BufReader::new(File::open(file)?))
    }

    /// Read a board from any buffered input, including the browser grid.
    pub fn read(input: impl BufRead) -> std::io::Result<Self> {
        use std::io::{Error, ErrorKind};
        let mut sudoku = Sudoku { board: [[0; 9]; 9] };
        for (row, line) in input.lines().enumerate() {
            let line = line?;
            if row >= 9 || line.len() > 9 {
                return Err(Error::new(
                    ErrorKind::InvalidData,
                    "Board must fit in 9 × 9",
                ));
            }
            for (col, byte) in line.bytes().enumerate() {
                match byte {
                    b' ' | b'0' => {}
                    b'1'..=b'9' if sudoku.get_possible(row, col).contains(&(byte - b'0')) => {
                        sudoku.board[row][col] = byte - b'0';
                    }
                    _ => {
                        return Err(Error::new(
                            ErrorKind::InvalidData,
                            "Invalid or conflicting clue",
                        ))
                    }
                }
            }
        }
        Ok(sudoku)
    }

    /// Solve the puzzle in place and report whether a solution exists.
    pub fn solve(&mut self) -> bool {
        self.solve_helper()
    }

    /// Access one row of the board for display.
    pub fn row(&self, row: usize) -> &[u8; 9] {
        &self.board[row]
    }

    /// Returns the possible values that are valid at a certain row and col
    fn get_possible(&self, i: usize, j: usize) -> Vec<u8> {
        let mut possible = vec![];
        for x in 1..=9 {
            let mut contains = false;
            for idx in 0..9 {
                if self.board[idx][j] == x
                    || self.board[i][idx] == x
                    || self.board[i / 3 * 3 + idx / 3][j / 3 * 3 + idx % 3] == x
                {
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
    fn solve_helper(&mut self) -> bool {
        let mut next: Option<(usize, usize, Vec<u8>)> = None;
        for row in 0..9 {
            for col in 0..9 {
                if self.board[row][col] != 0 {
                    continue;
                }
                let possible = self.get_possible(row, col);
                if possible.is_empty() {
                    return false;
                }
                if next
                    .as_ref()
                    .map_or(true, |(_, _, best)| possible.len() < best.len())
                {
                    next = Some((row, col, possible));
                }
            }
        }
        let Some((row, col, possible)) = next else { return true };
        for digit in possible {
            self.board[row][col] = digit;
            if self.solve_helper() {
                return true;
            }
        }
        self.board[row][col] = 0;
        false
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
