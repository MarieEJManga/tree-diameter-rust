use criterion::{criterion_group, criterion_main, Criterion};
use std::hint::black_box;
use std::fs;
use std::path::PathBuf;

use tree_diameter_generated::{bfs_diameter, tree_dp::tree_diameter};

fn load_test_case(number: usize) -> (Vec<Vec<usize>>, usize) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let input_path = manifest_dir
        .join("tests")
        .join("inout")
        .join(format!("{}.in", number));

    let output_path = manifest_dir
        .join("tests")
        .join("inout")
        .join(format!("{}.out", number));

    let input = fs::read_to_string(input_path).expect("Could not read input file");
    let output = fs::read_to_string(output_path).expect("Could not read output file");

    let mut values = input.split_whitespace();

    let n: usize = values.next().unwrap().parse().unwrap();
    let mut adj = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a: usize = values.next().unwrap().parse::<usize>().unwrap() - 1;
        let b: usize = values.next().unwrap().parse::<usize>().unwrap() - 1;

        adj[a].push(b);
        adj[b].push(a);
    }

    let expected: usize = output.trim().parse().unwrap();

    (adj, expected)
}

fn benchmark_tree_diameter(c: &mut Criterion) {
    for case_number in 1..=18 {
        let (adj, expected) = load_test_case(case_number);

        assert_eq!(bfs_diameter(&adj), expected);
        assert_eq!(tree_diameter(&adj), expected);

        c.bench_function(
            &format!("case_{:02}/bfs_two_pass", case_number),
            |b| b.iter(|| black_box(bfs_diameter(black_box(&adj)))),
        );

        c.bench_function(
            &format!("case_{:02}/tree_dp_iterative", case_number),
            |b| b.iter(|| black_box(tree_diameter(black_box(&adj)))),
        );
    }
}

criterion_group!(benches, benchmark_tree_diameter);
criterion_main!(benches);
