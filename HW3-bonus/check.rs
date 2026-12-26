// Конечные проверки к доказательствам B и C.
fn interpolants() {
    for m in 0..32 {
        let [p, q, a, b, c] = [1, 2, 4, 8, 16].map(|i| m & i != 0);
        let left = p && a || q && b;
        let right = p || q || c;
        let i = p || q;
        assert!(!left || i);
        assert!(!i || right);
        for j in [p && q, p] {
            assert!(!(p && q) || j);
            assert!(!j || p || q && c);
        }
    }
}
fn doors() {
    let safe = |s: u8| s != 3;
    for s in 0u8..4 {
        let moves = [
            (s & 2 == 0, s | 1),
            (s & 1 == 0, s | 2),
            (s & 1 != 0, s & !1),
            (s & 2 != 0, s & !2),
        ];
        for (enabled, t) in moves {
            assert!(!safe(s) || !enabled || safe(t))
        }
    }
    let open_inner = 0u8 | 2;
    assert!(safe(open_inner) && !safe(open_inner | 1));
}
fn locks(n: u32) {
    let invariant = |free: bool, h: u32| u32::from(free) + h.count_ones() == 1;
    let mut bad = false;
    for free in [false, true] {
        for h in 0u32..1 << n {
            for i in 0..n {
                let bit = 1 << i;
                for (enabled, f2, h2) in [(free, false, h | bit), (h & bit != 0, true, h & !bit)] {
                    if !enabled {
                        continue;
                    }
                    if invariant(free, h) {
                        assert!(invariant(f2, h2))
                    }
                    bad |= h.count_ones() <= 1 && h2.count_ones() > 1;
                }
            }
        }
    }
    assert_eq!(bad, n >= 2);
}
fn main() {
    interpolants();
    doors();
    for n in 1..=10 {
        locks(n)
    }
    println!("Проверены 32 оценки, 4 состояния шлюза и блокировки при N = 1..10.");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn logic() {
        interpolants()
    }
    #[test]
    fn gateway() {
        doors()
    }
    #[test]
    fn mutex() {
        for n in 1..=10 {
            locks(n)
        }
    }
}
