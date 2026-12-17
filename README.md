# Caltech Coursework Highlights

**[Try the Sudoku solver in your browser](https://ndalia.github.io/rust-mini-projects/)**

Choose one of six sample puzzles or enter your own clues. The Rust solver runs through WebAssembly on your device and fills the remaining cells.

Selected work by Neha Dalia. The Rust Sudoku CLI is runnable. The machine learning notes describe results from the original coursework.

| Course | Work |
| --- | --- |
| CS 11, Computer Language Lab, Winter 2023 | Sudoku backtracking solver |
| CS 155, Machine Learning and Data Mining, Winter 2022 | [Selected poetry mini-project figures](notes/cs155.md) |
| CS 156a, Learning Systems, Fall 2021 | [MNIST neural-network experiments](notes/cs156a.md) |

## Run Sudoku

```sh
cargo run --locked -- src/board_easy1.txt
```

The solver tries legal digits and backtracks when a choice leads to a dead end. Inputs are course-format 9 × 9 text boards with spaces for empty cells.

## Build the browser demo

With Rust installed, run:

```sh
rustup target add wasm32-unknown-unknown
./scripts/build-web.sh
python3 -m http.server 8000 --directory build-web
```

Open <http://localhost:8000>. GitHub Pages serves the built files from the `gh-pages` branch.
