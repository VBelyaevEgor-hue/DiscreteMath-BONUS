use std::{cmp::Reverse, collections::BTreeSet, io::Write};
const N: usize = 10_000;
const M: usize = 50_000;
const SIZE: usize = 500;
const SEED: u64 = 20260923;

// SplitMix64. Отбрасываем короткий хвост до взятия остатка.
struct Rng(u64);
impl Rng {
    fn pick(&mut self, n: usize) -> usize {
        let d = n as u64;
        loop {
            self.0 = self.0.wrapping_add(0x9e3779b97f4a7c15);
            let mut z = self.0;
            z = (z ^ (z >> 30)).wrapping_mul(0xbf58476d1ce4e5b9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94d049bb133111eb);
            z ^= z >> 31;
            if z >= d.wrapping_neg() % d {
                return (z % d) as usize;
            }
        }
    }
}
type Edges = BTreeSet<(usize, usize)>;
fn generate(local: usize, hub: usize) -> Edges {
    let mut rng = Rng(SEED);
    let mut edges = Edges::new();
    while edges.len() < M {
        let u = rng.pick(N);
        let g = if rng.pick(100) < local {
            u / SIZE
        } else {
            rng.pick(N / SIZE)
        };
        let v = g * SIZE
            + if rng.pick(100) < hub {
                0
            } else {
                rng.pick(SIZE)
            };
        if u != v {
            edges.insert((u, v));
        }
    }
    edges
}
fn graph(n: usize, edges: &Edges) -> Vec<Vec<usize>> {
    let mut adj = vec![vec![]; n];
    for &(u, v) in edges {
        adj[u].push(v);
        adj[v].push(u);
    }
    adj
}
fn top(adj: &[Vec<usize>], k: usize) -> Vec<usize> {
    let mut ids: Vec<_> = (0..adj.len()).collect();
    ids.sort_by_key(|&u| (Reverse(adj[u].len()), u));
    ids.truncate(k);
    ids
}
#[derive(Debug, PartialEq)]
struct Stats {
    components: usize,
    largest: usize,
    diam: usize,
    pair: (usize, usize),
    close: usize,
    reachable: usize,
}
fn stats(adj: &[Vec<usize>], removed: &[usize]) -> Stats {
    let n = adj.len();
    let mut dead = vec![false; n];
    for &v in removed {
        dead[v] = true
    }
    let mut seen = vec![false; n];
    let mut s = Stats {
        components: 0,
        largest: 0,
        diam: 0,
        pair: (0, 0),
        close: 0,
        reachable: 0,
    };
    let mut dist = vec![usize::MAX; n];
    let mut q = Vec::with_capacity(n);
    for start in 0..n {
        if dead[start] {
            continue;
        }
        let first = !seen[start];
        if first {
            s.components += 1;
        }
        q.clear();
        q.push(start);
        dist.fill(usize::MAX);
        dist[start] = 0;
        let mut i = 0;
        while i < q.len() {
            let u = q[i];
            i += 1;
            if first {
                seen[u] = true
            }
            let d = dist[u];
            if start < u {
                s.reachable += 1;
                s.close += usize::from(d <= 6);
                if d > s.diam {
                    s.diam = d;
                    s.pair = (start, u)
                }
            }
            for &v in &adj[u] {
                if dist[v] == usize::MAX && !dead[v] {
                    dist[v] = d + 1;
                    q.push(v)
                }
            }
        }
        s.largest = s.largest.max(q.len());
    }
    s
}
fn main() -> std::io::Result<()> {
    let dump = std::env::args().nth(1).as_deref() == Some("--edges");
    println!(
        "local,hub,internal,removed,n,components,largest,diam,u,v,close,reachable,total,percent"
    );
    for (local, hub) in [(90, 20), (0, 0), (60, 20), (90, 0), (60, 0)] {
        let edges = generate(local, hub);
        if dump && (local, hub) == (90, 20) {
            let mut f = std::io::BufWriter::new(std::fs::File::create("edges.csv")?);
            writeln!(f, "source,target")?;
            for (u, v) in &edges {
                writeln!(f, "{u},{v}")?
            }
            f.flush()?;
        }
        let adj = graph(N, &edges);
        let internal = edges.iter().filter(|(u, v)| u / SIZE == v / SIZE).count();
        let hubs = top(&adj, N / SIZE);
        if (local, hub) == (90, 20) {
            eprintln!(
                "Вершины и степени: {:?}",
                hubs.iter().map(|&u| (u, adj[u].len())).collect::<Vec<_>>()
            )
        }
        for k in [0, hubs.len()] {
            if k > 0 && (local, hub) != (90, 20) {
                continue;
            }
            let s = stats(&adj, &hubs[..k]);
            let n = N - k;
            let total = n * (n - 1) / 2;
            println!(
                "{local},{hub},{internal},{k},{n},{},{},{},{},{},{},{},{total},{:.6}",
                s.components,
                s.largest,
                s.diam,
                s.pair.0,
                s.pair.1,
                s.close,
                s.reachable,
                100.0 * s.close as f64 / total as f64
            );
        }
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn chain() {
        let a = graph(8, &(0..7).map(|i| (i + 1, i)).collect());
        assert_eq!(
            stats(&a, &[]),
            Stats {
                components: 1,
                largest: 8,
                diam: 7,
                pair: (0, 7),
                close: 27,
                reachable: 28
            }
        );
        let s = stats(&a, &[3]);
        assert_eq!((s.components, s.largest, s.diam, s.close), (2, 4, 3, 9));
    }
    #[test]
    fn opposite() {
        let a = graph(3, &Edges::from([(0, 1), (1, 0)]));
        assert_eq!(a[1].len(), 2);
        assert_eq!(stats(&a, &[]).close, 1);
        assert_eq!(top(&a, 1), [0]);
    }
    #[test]
    fn model() {
        let e = generate(90, 20);
        assert_eq!(e.len(), M);
        assert!(e.iter().all(|&(i, j)| i < N && j < N && i != j));
        assert_eq!(e, generate(90, 20));
        assert_eq!(graph(N, &e).iter().map(Vec::len).sum::<usize>(), 2 * M);
    }
}
