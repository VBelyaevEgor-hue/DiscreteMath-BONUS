use std::{env, hint::black_box, time::Instant};

type Set = u64;
fn subset(a: Set, b: Set) -> bool {
    a & !b == 0
}
fn cardinality(a: Set) -> u32 {
    a.count_ones()
}
fn power(a: Set) -> impl Iterator<Item = Set> {
    std::iter::successors(Some(a), move |&x| (x != 0).then(|| (x - 1) & a))
}
fn show(s: Set) -> String {
    let xs: Vec<_> = (0..64)
        .filter(|i| s & (1 << i) != 0)
        .map(|i| i.to_string())
        .collect();
    format!("{{{}}}", xs.join(", "))
}

enum Expr {
    Var(usize),
    Not(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
}
impl Expr {
    fn eval(&self, v: &[Set], mask: Set) -> Set {
        match self {
            Self::Var(i) => v[*i],
            Self::Not(x) => mask ^ x.eval(v, mask),
            Self::Bin(op, l, r) => {
                let (a, b) = (l.eval(v, mask), r.eval(v, mask));
                match op {
                    '|' => a | b,
                    '&' => a & b,
                    '-' => a & !b,
                    '^' => a ^ b,
                    _ => unreachable!(),
                }
            }
        }
    }
}
struct Parser {
    chars: Vec<char>,
    pos: usize,
    names: Vec<char>,
}
impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.pos).copied().map(|c| match c {
            '∪' => '|',
            '∩' => '&',
            '∖' => '-',
            '△' | 'Δ' | '⊕' => '^',
            '¬' | '~' => '!',
            _ => c,
        })
    }
    fn take(&mut self, c: char) -> bool {
        if self.peek() == Some(c) {
            self.pos += 1;
            true
        } else {
            false
        }
    }
    fn err(&self, s: &str) -> String {
        format!(
            "Позиция {} без пробелов: {s} (найдено {})",
            self.pos + 1,
            self.peek().map_or("конец".into(), |c| c.to_string())
        )
    }
    fn expr(&mut self, min: u8) -> Result<Expr, String> {
        let mut lhs = if self.take('!') {
            Expr::Not(Box::new(self.expr(4)?))
        } else if self.take('(') {
            let x = self.expr(1)?;
            if !self.take(')') {
                return Err(self.err("ожидалась ')'"));
            }
            x
        } else if let Some(c @ 'A'..='Z') = self.peek() {
            self.pos += 1;
            if !self.names.contains(&c) {
                self.names.push(c)
            }
            Expr::Var(self.names.iter().position(|&x| x == c).unwrap())
        } else {
            return Err(self.err("ожидалась переменная A–Z, дополнение или '('"));
        };
        while let Some(op) = self.peek() {
            let prec = match op {
                '|' => 1,
                '^' => 2,
                '&' | '-' => 3,
                _ => break,
            };
            if prec < min {
                break;
            }
            self.pos += 1;
            lhs = Expr::Bin(op, Box::new(lhs), Box::new(self.expr(prec + 1)?));
        }
        Ok(lhs)
    }
}
struct Identity {
    lhs: Expr,
    rhs: Expr,
    names: Vec<char>,
}
#[derive(Debug)]
struct Report {
    checked: u128,
    example: Option<(Vec<Set>, Set, Set)>,
}
impl Identity {
    fn parse(s: &str) -> Result<Self, String> {
        let mut p = Parser {
            chars: s.chars().filter(|c| !c.is_whitespace()).collect(),
            pos: 0,
            names: vec![],
        };
        let lhs = p.expr(1)?;
        if !p.take('=') {
            return Err(p.err("ожидалось '='"));
        }
        let rhs = p.expr(1)?;
        if p.peek().is_some() {
            return Err(p.err("лишний символ после выражения"));
        }
        Ok(Self {
            lhs,
            rhs,
            names: p.names,
        })
    }
    fn check(&self, n: u32, fast: bool) -> Result<Report, String> {
        if n > 64 {
            return Err("маска допускает n от 0 до 64".into());
        }
        let bits = if fast { n.min(1) } else { n };
        let total = 1u128
            .checked_shl(bits * self.names.len() as u32)
            .ok_or("слишком много наборов для счётчика u128")?;
        let mask = ((1u128 << bits) - 1) as Set;
        let mut v = vec![0; self.names.len()];
        for i in 0..total {
            let mut t = i;
            for val in &mut v {
                *val = t as Set & mask;
                t >>= bits;
            }
            let (a, b) = (self.lhs.eval(&v, mask), self.rhs.eval(&v, mask));
            if a != b {
                // При переносе свидетеля дополнение считаем относительно всего U.
                let full = ((1u128 << n) - 1) as Set;
                let (left, right) = (self.lhs.eval(&v, full), self.rhs.eval(&v, full));
                return Ok(Report {
                    checked: i + 1,
                    example: Some((v, left, right)),
                });
            }
        }
        Ok(Report {
            checked: total,
            example: None,
        })
    }
    fn print(&self, n: u32, fast: bool) -> Result<(), String> {
        let r = self.check(n, fast)?;
        print!(
            "{}: {} наборов",
            if fast {
                "поэлементно"
            } else {
                "полный перебор"
            },
            r.checked
        );
        if let Some((v, a, b)) = r.example {
            print!(", опечатка:");
            for (name, x) in self.names.iter().zip(v) {
                print!(" {name}={}", show(x))
            }
            println!(", слева {}, справа {}", show(a), show(b));
        } else {
            println!(", закон")
        }
        Ok(())
    }
}
const CASES: [(&str, bool); 7] = [
    ("!(A ∪ B) = !A ∩ !B", true),
    ("!(A ∩ B) = !A ∪ !B", true),
    ("A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C)", true),
    ("!!A = A", true),
    ("A ∖ B = A", false),
    ("A △ B = B △ A", true),
    ("(A ∖ B) ∖ C = A ∖ (B ∖ C)", false),
];
fn bench() -> Result<(), String> {
    let eq = Identity::parse("(A|B)&(C|D)=(C|D)&(A|B)")?;
    println!("n,full_count,fast_count,full_ns,fast_ns,ratio");
    for n in 1..=8 {
        let measure = |fast: bool, reps: u32| -> Result<f64, String> {
            let start = Instant::now();
            for _ in 0..reps {
                let r = black_box(&eq).check(black_box(n), fast)?;
                assert!(r.example.is_none());
                black_box(r);
            }
            Ok(start.elapsed().as_secs_f64() * 1e9 / reps as f64)
        };
        let a = measure(false, (1_048_576u64 >> (4 * n)).max(1) as u32)?;
        let b = measure(true, 65536)?;
        println!("{n},{},16,{a:.2},{b:.2},{:.2}", 1u64 << (4 * n), a / b);
    }
    Ok(())
}
fn main() -> Result<(), String> {
    let args: Vec<_> = env::args().skip(1).collect();
    match args.as_slice() {
        [] => {
            println!(
                "P({}) = {:?}, мощность исходного множества {}, включение {}",
                show(5),
                power(5).map(show).collect::<Vec<_>>(),
                cardinality(5),
                subset(1, 5)
            );
            for (s, want) in CASES {
                println!(
                    "{s} | прогноз: {}",
                    if want {
                        "закон"
                    } else {
                        "опечатка"
                    }
                );
                let eq = Identity::parse(s)?;
                for fast in [false, true] {
                    eq.print(3, fast)?;
                    assert_eq!(eq.check(3, fast)?.example.is_none(), want);
                }
            }
            Ok(())
        }
        [flag] if flag == "bench" => bench(),
        [mode, n, s] if mode == "full" || mode == "fast" => {
            Identity::parse(s)?.print(n.parse().map_err(|_| "ожидалось целое n")?, mode == "fast")
        }
        _ => Err("taskA [bench | (full|fast) n 'A|B=B|A']".into()),
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn subsets() {
        assert_eq!(power(0).collect::<Vec<_>>(), [0]);
        for a in 0..256 {
            let v = power(a).collect::<Vec<_>>();
            assert_eq!(v.len(), 1 << cardinality(a));
            assert!(v.iter().all(|&x| subset(x, a)));
            assert!(v.windows(2).all(|p| p[0] > p[1]));
        }
    }
    #[test]
    fn invalid() {
        for s in ["A=B)", "(A=B", "A=", "=B", "A?=B", "A==B", "A B=C"] {
            assert!(Identity::parse(s).is_err())
        }
    }
    #[test]
    fn compare() {
        for (s, law) in CASES {
            let eq = Identity::parse(s).unwrap();
            for n in 0..=4 {
                for fast in [false, true] {
                    let r = eq.check(n, fast).unwrap();
                    assert_eq!(r.example.is_none(), law || n == 0);
                    if let Some((_, a, b)) = r.example {
                        assert_ne!(a, b)
                    } else {
                        assert_eq!(
                            r.checked,
                            1u128 << ((if fast { n.min(1) } else { n }) * eq.names.len() as u32)
                        )
                    }
                }
            }
        }
    }
    #[test]
    fn syntax() {
        for s in ["A|B&C=A|(B&C)", "A-B-C=(A-B)-C", "¬A=~A"] {
            assert!(Identity::parse(s)
                .unwrap()
                .check(3, false)
                .unwrap()
                .example
                .is_none());
        }
        assert_eq!(
            Identity::parse("!A=A")
                .unwrap()
                .check(64, true)
                .unwrap()
                .example
                .unwrap()
                .1,
            u64::MAX
        );
    }
}
