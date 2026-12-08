use std::collections::VecDeque;

pub mod tree_dp;

pub fn bfs_diameter(adj: &[Vec<usize>]) -> usize {
    fn bfs(start: usize, adj: &[Vec<usize>]) -> (usize, usize) {
        let mut dist = vec![usize::MAX; adj.len()];
        let mut queue = VecDeque::new();

        dist[start] = 0;
        queue.push_back(start);

        let mut farthest = start;

        while let Some(node) = queue.pop_front() {
            for &next in &adj[node] {
                if dist[next] == usize::MAX {
                    dist[next] = dist[node] + 1;
                    queue.push_back(next);

                    if dist[next] > dist[farthest] {
                        farthest = next;
                    }
                }
            }
        }

        (farthest, dist[farthest])
    }

    if adj.is_empty() {
        return 0;
    }

    let (endpoint, _) = bfs(0, adj);
    let (_, diameter) = bfs(endpoint, adj);

    diameter
}
