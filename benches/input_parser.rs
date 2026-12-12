use criterion::{criterion_group, criterion_main, Criterion};
use std::fs;
use std::hint::black_box;
use std::path::PathBuf;

fn parse_string(input: &str) -> Vec<Vec<usize>> {
    let mut values = input.split_whitespace();

    let n: usize = values.next().unwrap().parse().unwrap();
    let mut adj = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a = values.next().unwrap().parse::<usize>().unwrap() - 1;
        let b = values.next().unwrap().parse::<usize>().unwrap() - 1;

        adj[a].push(b);
        adj[b].push(a);
    }

    adj
}

fn next_usize(input: &[u8], index: &mut usize) -> usize {
    while *index < input.len() && input[*index].is_ascii_whitespace() {
        *index += 1;
    }

    let mut number = 0usize;

    while *index < input.len() && input[*index].is_ascii_digit() {
        number = number * 10 + (input[*index] - b'0') as usize;
        *index += 1;
    }

    number
}

fn parse_bytes(input: &[u8]) -> Vec<Vec<usize>> {
    let mut index = 0;
    let n = next_usize(input, &mut index);
    let mut adj = vec![Vec::new(); n];

    for _ in 0..n - 1 {
        let a = next_usize(input, &mut index) - 1;
        let b = next_usize(input, &mut index) - 1;

        adj[a].push(b);
        adj[b].push(a);
    }

    adj
}

fn benchmark_input_parsing(c: &mut Criterion) {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));

    for case_number in 1..=18 {
        let input_path = manifest_dir
            .join("tests")
            .join("inout")
            .join(format!("{}.in", case_number));

        let input = fs::read(input_path).expect("Could not read input file");
        let input_string = std::str::from_utf8(&input).unwrap();

        let old_result = parse_string(input_string);
        let new_result = parse_bytes(&input);

        assert_eq!(old_result, new_result);

        c.bench_function(
            &format!("case_{:02}/string_parser", case_number),
            |b| b.iter(|| black_box(parse_string(black_box(input_string)))),
        );

        c.bench_function(
            &format!("case_{:02}/byte_parser", case_number),
            |b| b.iter(|| black_box(parse_bytes(black_box(&input)))),
        );
    }
}

criterion_group!(benches, benchmark_input_parsing);
criterion_main!(benches);
