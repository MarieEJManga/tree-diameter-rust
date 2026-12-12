
use std::io::{self, Read};
use tree_diameter_generated::bfs_diameter;

// Read the next integer directly from the input bytes.
fn next_usize(input: &[u8], index: &mut usize) -> usize {
    // Skip spaces, newlines and other whitespace.
    while *index < input.len() && input[*index].is_ascii_whitespace() {
        *index += 1;
    }

    let mut number = 0usize;

    // Convert digit bytes directly into a number.
    while *index < input.len() && input[*index].is_ascii_digit() {
        number = number * 10 + (input[*index] - b'0') as usize;
        *index += 1;
    }

    number
}

fn main() {
    // Read input as raw bytes instead of a String.
    let mut input = Vec::new();
    io::stdin().read_to_end(&mut input).unwrap();

    let mut index = 0;

    let n = next_usize(&input, &mut index);

    let mut adj = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a = next_usize(&input, &mut index) - 1;
        let b = next_usize(&input, &mut index) - 1;

        adj[a].push(b);
        adj[b].push(a);
    }

    println!("{}", bfs_diameter(&adj));
}
