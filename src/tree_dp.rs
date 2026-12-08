pub fn tree_diameter(adj: &[Vec<usize>]) -> usize {
    let n = adj.len();

    if n == 0 {
        return 0;
    }

    let mut parent = vec![usize::MAX; n];
    let mut order = Vec::with_capacity(n);
    let mut stack = vec![0];

    parent[0] = 0;

    while let Some(node) = stack.pop() {
        order.push(node);

        for &next in &adj[node] {
            if next != parent[node] {
                parent[next] = node;
                stack.push(next);
            }
        }
    }

    let mut depth = vec![0; n];
    let mut diameter = 0;

    for &node in order.iter().rev() {
        let mut longest = 0;
        let mut second_longest = 0;

        for &next in &adj[node] {
            if parent[next] == node {
                let d = depth[next] + 1;

                if d > longest {
                    second_longest = longest;
                    longest = d;
                } else if d > second_longest {
                    second_longest = d;
                }
            }
        }

        depth[node] = longest;
        diameter = diameter.max(longest + second_longest);
    }

    diameter
}

#[cfg(test)]
mod tests {
    use super::tree_diameter;

    #[test]
    fn test_single_node() {
        let adj = vec![vec![]];
        assert_eq!(tree_diameter(&adj), 0);
    }

    #[test]
    fn test_straight_path() {
        let adj = vec![
            vec![1],
            vec![0, 2],
            vec![1, 3],
            vec![2],
        ];
        assert_eq!(tree_diameter(&adj), 3);
    }

    #[test]
    fn test_star_tree() {
        let adj = vec![
            vec![1, 2, 3, 4],
            vec![0],
            vec![0],
            vec![0],
            vec![0],
        ];
        assert_eq!(tree_diameter(&adj), 2);
    }

    #[test]
    fn test_sample_tree() {
        let adj = vec![
            vec![1, 2],
            vec![0],
            vec![0, 3, 4],
            vec![2],
            vec![2],
        ];
        assert_eq!(tree_diameter(&adj), 3);
    }
}
