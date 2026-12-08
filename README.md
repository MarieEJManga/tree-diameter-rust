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

## CSES Submission

- Problem: Tree Diameter (1131)
- Status: Accepted
- Submission result: https://cses.fi/problemset/result/19547088/
