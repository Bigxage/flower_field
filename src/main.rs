// FILE: src/main.rs

// This line imports the annotate function from your lib.rs
// 'flower_field' is the name of your package in Cargo.toml
use flower_field::annotate;

fn main() {
    // 1. Create a sample board (Vector of string slices)
    let my_board = vec![" * * ", "  * ", "  * ", "     "];

    println!("--- Input Board ---");
    for row in &my_board {
        println!("{}", row);
    }

    // 2. Call your logic function from lib.rs
    let result = annotate(&my_board);

    // 3. Print the result
    println!("\n--- Solved Board ---");
    for row in result {
        println!("{}", row);
    }
}
