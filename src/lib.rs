// FILE: src/lib.rs
use std::cmp;

// Input: A slice of string slices
// Output: A Vector of Strings
pub fn annotate(minefield: &[&str]) -> Vec<String> {
    let rows = minefield.len();
    if rows == 0 {
        return vec![];
    }
    let cols = minefield[0].len();

    let mut result_board = Vec::new();

    for (y, row) in minefield.iter().enumerate() {
        let mut new_row_string = String::new();

        for (x, ch) in row.chars().enumerate() {
            if ch == '*' {
                new_row_string.push('*');
            } else {
                let mines = count_mines(minefield, x, y, rows, cols);
                if mines > 0 {
                    new_row_string.push_str(&mines.to_string());
                } else {
                    new_row_string.push(' ');
                }
            }
        }
        result_board.push(new_row_string);
    }
    result_board
}

fn count_mines(board: &[&str], x: usize, y: usize, rows: usize, cols: usize) -> usize {
    let mut count = 0;

    // We suppress the warning here because index-based looping is cleaner for 2D grids
    #[allow(clippy::needless_range_loop)] 
    for i in y.saturating_sub(1)..=cmp::min(y + 1, rows - 1) {
        for j in x.saturating_sub(1)..=cmp::min(x + 1, cols - 1) {
            
            // Skip the center cell (the one we are standing on)
            if i == y && j == x { continue; }
            
            if let Some(c) = board[i].chars().nth(j) {
                if c == '*' { count += 1; }
            }
        }
    }
    count
}