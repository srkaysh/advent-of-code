use std::cmp::{Ordering, Reverse};
use std::collections::{BinaryHeap, HashMap, VecDeque};
use std::hash::Hash;
use std::ops::Add;

/// Computes shortest unweighted distances from `start` to all reachable nodes.
pub fn bfs_distances<N, FN, IN>(start: N, mut neighbors: FN) -> HashMap<N, usize>
where
    N: Eq + Hash + Clone,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = N>,
{
    let mut dist = HashMap::new();
    let mut queue = VecDeque::new();
    dist.insert(start.clone(), 0);
    queue.push_back(start);

    while let Some(cur) = queue.pop_front() {
        let d = dist[&cur];
        for next in neighbors(&cur) {
            if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(next.clone()) {
                e.insert(d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

/// Finds a shortest unweighted path from `start` to the first node matching `is_goal`.
pub fn bfs_shortest_path<N, FN, IN, FS>(
    start: N,
    mut neighbors: FN,
    mut is_goal: FS,
) -> Option<(usize, Vec<N>)>
where
    N: Eq + Hash + Clone,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = N>,
    FS: FnMut(&N) -> bool,
{
    let mut parent: HashMap<N, Option<N>> = HashMap::new();
    let mut queue = VecDeque::new();
    parent.insert(start.clone(), None);
    queue.push_back(start);

    while let Some(cur) = queue.pop_front() {
        if is_goal(&cur) {
            let mut path = Vec::new();
            let mut node = Some(cur);
            while let Some(n) = node {
                let prev = parent.get(&n).and_then(Clone::clone);
                path.push(n);
                node = prev;
            }
            path.reverse();
            let steps = path.len().saturating_sub(1);
            return Some((steps, path));
        }

        for next in neighbors(&cur) {
            if !parent.contains_key(&next) {
                parent.insert(next.clone(), Some(cur.clone()));
                queue.push_back(next);
            }
        }
    }
    None
}

#[derive(Clone, Eq, PartialEq)]
struct HeapItem<C, N> {
    cost: C,
    node: N,
}

impl<C: Ord, N: Eq> Ord for HeapItem<C, N> {
    fn cmp(&self, other: &Self) -> Ordering {
        Reverse(&self.cost).cmp(&Reverse(&other.cost))
    }
}

impl<C: Ord, N: Eq> PartialOrd for HeapItem<C, N> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Computes non-negative weighted shortest distances from `start` via Dijkstra's algorithm.
pub fn dijkstra_distances<N, C, FN, IN>(start: N, mut neighbors: FN) -> HashMap<N, C>
where
    N: Eq + Hash + Clone,
    C: Ord + Copy + Default + Add<Output = C>,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, C)>,
{
    let mut dist: HashMap<N, C> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start.clone(), C::default());
    heap.push(HeapItem {
        cost: C::default(),
        node: start,
    });

    while let Some(HeapItem { cost, node }) = heap.pop() {
        if dist.get(&node).is_some_and(|&best| cost > best) {
            continue;
        }
        for (next, weight) in neighbors(&node) {
            let next_cost = cost + weight;
            let improved = dist.get(&next).is_none_or(|&best| next_cost < best);
            if improved {
                dist.insert(next.clone(), next_cost);
                heap.push(HeapItem {
                    cost: next_cost,
                    node: next,
                });
            }
        }
    }
    dist
}

/// Finds the minimum-cost path from `start` to the first node matching `is_goal`.
pub fn dijkstra<N, C, FN, IN, FS>(
    start: N,
    mut neighbors: FN,
    mut is_goal: FS,
) -> Option<(C, Vec<N>)>
where
    N: Eq + Hash + Clone,
    C: Ord + Copy + Default + Add<Output = C>,
    FN: FnMut(&N) -> IN,
    IN: IntoIterator<Item = (N, C)>,
    FS: FnMut(&N) -> bool,
{
    let mut dist: HashMap<N, C> = HashMap::new();
    let mut parent: HashMap<N, N> = HashMap::new();
    let mut heap = BinaryHeap::new();

    dist.insert(start.clone(), C::default());
    heap.push(HeapItem {
        cost: C::default(),
        node: start,
    });

    while let Some(HeapItem { cost, node }) = heap.pop() {
        if dist.get(&node).is_some_and(|&best| cost > best) {
            continue;
        }
        if is_goal(&node) {
            let mut path = Vec::new();
            let mut cur = node;
            loop {
                path.push(cur.clone());
                match parent.get(&cur) {
                    Some(prev) => cur = prev.clone(),
                    None => break,
                }
            }
            path.reverse();
            return Some((cost, path));
        }

        for (next, weight) in neighbors(&node) {
            let next_cost = cost + weight;
            let improved = dist.get(&next).is_none_or(|&best| next_cost < best);
            if improved {
                dist.insert(next.clone(), next_cost);
                parent.insert(next.clone(), node.clone());
                heap.push(HeapItem {
                    cost: next_cost,
                    node: next,
                });
            }
        }
    }
    None
}

/// Disjoint Set Union (Union-Find) with path compression and union by size.
#[derive(Debug, Clone)]
pub struct UnionFind {
    parent: Vec<usize>,
    size: Vec<usize>,
    components: usize,
}

impl UnionFind {
    pub fn new(n: usize) -> Self {
        Self {
            parent: (0..n).collect(),
            size: vec![1; n],
            components: n,
        }
    }

    pub fn find(&mut self, mut x: usize) -> usize {
        while self.parent[x] != x {
            self.parent[x] = self.parent[self.parent[x]];
            x = self.parent[x];
        }
        x
    }

    pub fn union(&mut self, a: usize, b: usize) -> bool {
        let mut ra = self.find(a);
        let mut rb = self.find(b);
        if ra == rb {
            return false;
        }
        if self.size[ra] < self.size[rb] {
            std::mem::swap(&mut ra, &mut rb);
        }
        self.parent[rb] = ra;
        self.size[ra] += self.size[rb];
        self.components -= 1;
        true
    }

    pub fn size(&mut self, x: usize) -> usize {
        let r = self.find(x);
        self.size[r]
    }

    pub const fn components(&self) -> usize {
        self.components
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bfs_and_dijkstra_paths() {
        let (steps, path) = bfs_shortest_path(
            0usize,
            |&n| match n {
                0 => vec![1, 2],
                1 => vec![3],
                2 => vec![3, 4],
                _ => vec![],
            },
            |&n| n == 4,
        )
        .unwrap();
        assert_eq!(steps, 2);
        assert_eq!(path, vec![0, 2, 4]);

        let (cost, wpath) = dijkstra(
            "A",
            |&n| match n {
                "A" => vec![("B", 10u64), ("C", 2)],
                "C" => vec![("B", 3)],
                _ => vec![],
            },
            |&n| n == "B",
        )
        .unwrap();
        assert_eq!(cost, 5);
        assert_eq!(wpath, vec!["A", "C", "B"]);
    }

    #[test]
    fn union_find_merges() {
        let mut uf = UnionFind::new(5);
        assert_eq!(uf.components(), 5);
        assert!(uf.union(0, 1));
        assert!(uf.union(1, 2));
        assert!(!uf.union(0, 2));
        assert_eq!(uf.size(0), 3);
        assert_eq!(uf.components(), 3);
    }
}
