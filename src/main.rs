use std::io::{self, Read};
use tree_diameter_generated::bfs_diameter;

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();

    let mut iter = input.split_whitespace();

    let n: usize = iter.next().unwrap().parse().unwrap();

    let mut adj = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a: usize = iter.next().unwrap().parse::<usize>().unwrap() - 1;
        let b: usize = iter.next().unwrap().parse::<usize>().unwrap() - 1;

        adj[a].push(b);
        adj[b].push(a);
    }

    println!("{}", bfs_diameter(&adj));
}
