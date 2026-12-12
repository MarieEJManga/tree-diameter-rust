# CSES Tree Diameter (1131)

## Problem

Given a tree consisting of `n` nodes, find the diameter of the tree. The diameter is the maximum distance between any two nodes.

CSES problem: https://cses.fi/problemset/task/1131/

## Algorithms Implemented

This project implements and compares two approaches:

1. **Two-pass BFS:** Run BFS from an arbitrary node to find the farthest node, then run BFS again from that node. The second BFS gives the tree diameter.
2. **Iterative Tree DP:** Process nodes in reverse traversal order and calculate the two longest downward paths from each node.

Both implementations use adjacency lists and avoid recursive traversal for large trees.

## Complexity

Both algorithms have:
- Time complexity: O(n)
- Space complexity: O(n)

## Testing

The project includes:
- 4 unit tests for Tree DP
- 18 CSES test cases
- 22 passing tests in total

Run the tests:

```bash
cargo test
```

## Algorithm Benchmarking

Both algorithms were benchmarked using Criterion on all 18 provided CSES test cases.

The benchmark measures the execution time of each algorithm separately, using the same preconstructed adjacency list for both.

### Benchmark Interpretation

The results showed that neither algorithm was consistently faster across every test case.

- Two-pass BFS performed better in 10 of the 18 cases.
- Iterative Tree DP performed better in 8 of the 18 cases.
- Tree DP showed advantages on several larger test cases.
- Both algorithms have O(n) time complexity and O(n) space complexity.

The results indicate that performance depends on the input and implementation details. Neither approach is universally faster.

## Input Parsing Benchmark

The input-reading methods were also compared using Criterion on all 18 CSES test inputs.

Two approaches were evaluated:

1. **String parsing:** Read the input as a String, split it using `split_whitespace()`, and convert each token using `parse()`.
2. **Byte parsing:** Read raw input bytes and convert digit bytes directly into `usize` values.

Both methods produced identical adjacency lists for all 18 test cases.

### Input Parsing Benchmark Results

The following table shows the central estimates reported by Criterion.

| Test case | String parser | Byte parser |
|---|---:|---:|
| 1 | 354.24 ns | 194.81 ns |
| 2 | 292.07 ns | 199.85 ns |
| 3 | 319.04 ns | 199.46 ns |
| 4 | 313.42 ns | 199.17 ns |
| 5 | 291.29 ns | 193.33 ns |
| 6 | 34.535 ms | 27.278 ms |
| 7 | 35.978 ms | 27.065 ms |
| 8 | 34.605 ms | 27.872 ms |
| 9 | 34.411 ms | 30.132 ms |
| 10 | 35.280 ms | 29.143 ms |
| 11 | 65.369 ns | 50.302 ns |
| 12 | 28.794 ns | 26.230 ns |
| 13 | 330.34 ns | 199.08 ns |
| 14 | 93.009 ns | 65.738 ns |
| 15 | 162.12 ns | 103.12 ns |
| 16 | 11.970 ms | 8.882 ms |
| 17 | 149.36 ns | 101.77 ns |
| 18 | 32.903 ms | 27.114 ms |

### Input Parsing Interpretation

The byte-based parser was faster in all 18 measured test cases.

It avoids creating whitespace-separated string tokens and calling `parse()` for each number. Instead, it reads digit bytes directly and builds the adjacency list.

The improvement was particularly noticeable in the larger test cases. This demonstrates that reading and converting raw bytes can reduce input-parsing overhead for this problem.

The benchmark measures parsing and adjacency-list construction, not file-reading time. Results may vary depending on the machine and system load.

## CSES Submission

- Problem: Tree Diameter (1131)
- Status: Accepted
- Submission result: https://cses.fi/problemset/result/19547088/
