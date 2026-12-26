// Проверка конечных примеров из B и C, независимая от генератора графа.
fn step(rows: &[usize]) -> Vec<usize> {
    rows.iter()
        .map(|&r| {
            let mut out = r;
            for (k, &row) in rows.iter().enumerate() {
                if r & (1 << k) != 0 {
                    out |= row
                }
            }
            out
        })
        .collect()
}
fn warshall(mut rows: Vec<usize>) -> Vec<usize> {
    for k in 0..rows.len() {
        for i in 0..rows.len() {
            if rows[i] & (1 << k) != 0 {
                rows[i] |= rows[k]
            }
        }
    }
    rows
}
fn count(n: usize) -> [usize; 8] {
    let mut count = [0; 8];
    for m in 0..1usize << (n * n) {
        let a: Vec<_> = (0..n).map(|i| (m >> (i * n)) & ((1 << n) - 1)).collect();
        let has = |i: usize, j: usize| a[i] & (1 << j) != 0;
        let r = (0..n).all(|i| has(i, i));
        let (mut s, mut anti, mut conn) = (true, true, true);
        for i in 0..n {
            for j in 0..i {
                let (x, y) = (has(i, j), has(j, i));
                s &= x == y;
                anti &= !(x && y);
                conn &= x || y;
            }
        }
        let mut closure = step(&a);
        let t = closure == a;
        if n > 2 {
            closure = step(&closure)
        }
        assert_eq!(closure, warshall(a));
        for (i, p) in [true, r, s, anti, conn, s && anti, r && s && t, s && t]
            .into_iter()
            .enumerate()
        {
            count[i] += usize::from(p)
        }
    }
    count
}
fn main() {
    println!(
        "n: все, рефл., симм., антисимм., связные, симм.+антисимм., эквивалентности, симм.+транз."
    );
    for n in 1..=4 {
        println!("{n}: {:?}", count(n));
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn counts() {
        assert_eq!(count(2), [16, 4, 8, 12, 12, 4, 2, 5]);
        assert_eq!(count(3)[6], 5);
        assert_eq!(count(4), [65536, 4096, 1024, 11664, 11664, 16, 15, 52]);
    }
    #[test]
    fn not_idempotent() {
        let a = vec![2, 4, 8, 0];
        assert_ne!(step(&a), step(&step(&a)));
        assert_eq!(step(&step(&a)), warshall(a));
    }
}
