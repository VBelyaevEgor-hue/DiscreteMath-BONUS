use std::{collections::BTreeMap, env, fs};
type Mask = u64;
#[derive(Debug)]
struct Rule {
    from: Mask,
    needs: Vec<Mask>,
    banned: Mask,
}
impl Rule {
    fn holds(&self, m: Mask) -> bool {
        m & self.from == 0 || (m & self.banned == 0 && self.needs.iter().all(|d| m & d != 0))
    }
}
struct Book {
    names: Vec<String>,
    groups: Vec<Mask>,
    rules: Vec<Rule>,
}
fn version(s: &str) -> Result<u32, String> {
    s.parse().map_err(|_| format!("некорректная версия {s}"))
}
fn split(s: &str) -> Result<(&str, &str), String> {
    s.split_once('@')
        .filter(|(p, _)| !p.is_empty())
        .ok_or_else(|| format!("нужно имя@версия: {s}"))
}
impl Book {
    fn exact(&self, s: &str) -> Result<Mask, String> {
        self.names
            .iter()
            .position(|v| v == s)
            .map(|i| 1 << i)
            .ok_or_else(|| format!("нет ревизии {s}"))
    }
    fn choices(&self, s: &str) -> Result<Mask, String> {
        let (pkg, r) = split(s)?;
        let (lo, hi) = if let Some((a, b)) = r.split_once("..") {
            (
                version(a)?,
                if b.is_empty() { u32::MAX } else { version(b)? },
            )
        } else {
            (version(r)?, version(r)?)
        };
        if lo > hi {
            return Err("пустой диапазон".into());
        }
        let mut mask = 0;
        for (i, v) in self.names.iter().enumerate() {
            let (p, r) = split(v)?;
            if p == pkg && (lo..=hi).contains(&version(r)?) {
                mask |= 1 << i
            }
        }
        Ok(mask)
    }
    fn parse(text: &str) -> Result<Self, String> {
        let mut lines = text
            .lines()
            .map(|s| s.split('#').next().unwrap().trim())
            .filter(|s| !s.is_empty());
        let mut header = lines.next().ok_or("пустая книга")?.split_whitespace();
        if header.next() != Some("versions") {
            return Err("ожидалась строка versions".into());
        }
        let names: Vec<_> = header.map(str::to_string).collect();
        if names.is_empty() || names.len() > 24 {
            return Err("допустимо 1–24 ревизии".into());
        }
        let mut groups = BTreeMap::new();
        for (i, v) in names.iter().enumerate() {
            let (name, r) = split(v)?;
            if version(r)?.to_string() != r || names[..i].contains(v) {
                return Err(format!("повтор или неверный формат {v}"));
            }
            *groups.entry(name).or_insert(0u64) |= 1u64 << i;
        }
        let groups = groups.into_values().collect();
        let mut book = Self {
            names,
            groups,
            rules: vec![],
        };
        for l in lines {
            let row: Vec<_> = l.split_whitespace().collect();
            if row.len() < 3 {
                return Err(format!("неполная запись {l}"));
            }
            let mut rule = Rule {
                from: book.exact(row[0])?,
                needs: vec![],
                banned: 0,
            };
            match row[1] {
                "->" => {
                    for dep in &row[2..] {
                        rule.needs.push(book.choices(dep)?)
                    }
                }
                "!" if row.len() == 3 => rule.banned = book.exact(row[2])?,
                _ => return Err(format!("неверная запись {l}")),
            }
            book.rules.push(rule)
        }
        if book.rules.len() > 20 {
            return Err("не более 20 записей для перебора".into());
        }
        Ok(book)
    }
    fn models(&self, roots: Mask, banned: Mask, limit: u32, active: Mask) -> Vec<Mask> {
        let mut best = limit;
        let mut found = vec![];
        for m in 0u64..(1 << self.names.len()) {
            let size = m.count_ones();
            if m & roots != roots || m & banned != 0 || size > best {
                continue;
            }
            if self.groups.iter().any(|&g| (m & g).count_ones() > 1) {
                continue;
            }
            if self
                .rules
                .iter()
                .enumerate()
                .any(|(i, r)| active & (1 << i) != 0 && !r.holds(m))
            {
                continue;
            }
            if size < best {
                found.clear();
                best = size
            }
            found.push(m)
        }
        found
    }
    fn conflicts(&self, roots: Mask, banned: Mask, limit: u32) -> Vec<Mask> {
        let mut minimal = Vec::new();
        for a in 0u64..1 << self.rules.len() {
            // Любое собственное подмножество уже встречалось.
            if minimal.iter().any(|&p| p & a == p) {
                continue;
            }
            if self.models(roots, banned, limit, a).is_empty() {
                minimal.push(a)
            }
        }
        minimal
    }
}
fn main() -> Result<(), String> {
    let mut args = env::args().skip(1);
    let path = args
        .next()
        .ok_or("taskB book.txt smelter@1 [station@1] [-inserter@1] [max=4]")?;
    let b = Book::parse(&fs::read_to_string(path).map_err(|e| e.to_string())?)?;
    let (mut roots, mut banned, mut limit) = (0, 0, u32::MAX);
    for a in args {
        if let Some(v) = a.strip_prefix('-') {
            banned |= b.exact(v)?
        } else if let Some(k) = a.strip_prefix("max=") {
            limit = version(k)?
        } else {
            roots |= b.exact(&a)?
        }
    }
    if roots == 0 {
        return Err("укажите хотя бы один требуемый чертёж".into());
    }
    let res = b.models(roots, banned, limit, !0);
    if res.is_empty() {
        for mask in b.conflicts(roots, banned, limit) {
            let ids: Vec<_> = (0..b.rules.len())
                .filter(|i| mask & (1 << i) != 0)
                .map(|i| i + 1)
                .collect();
            println!("Конфликт записей при фиксированном запросе: {ids:?}");
        }
    }
    for m in res {
        let names: Vec<_> = b
            .names
            .iter()
            .enumerate()
            .filter(|(i, _)| m & (1 << i) != 0)
            .map(|(_, s)| s.as_str())
            .collect();
        println!("{}: {}", names.len(), names.join(" "));
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    const TEXT: &str = include_str!("book.txt");
    #[test]
    fn smelter() {
        let b = Book::parse(TEXT).unwrap();
        assert_eq!(b.models(1, 0, 4, !0), [53, 75]);
        assert_eq!(b.models(1, 8, 4, !0), [53]);
        assert!(b.models(1, 0, 3, !0).is_empty());
    }
    #[test]
    fn conflict() {
        let b = Book::parse(TEXT).unwrap();
        assert_eq!(b.conflicts(129, 0, 8), [20]);
        for a in 0..32 {
            assert_eq!(b.models(129, 0, 8, a).is_empty(), a & 20 == 20);
        }
    }
    #[test]
    fn ranges() {
        let b = Book::parse(&TEXT.replace("power@1\ninserter", "power@1..\ninserter")).unwrap();
        assert_eq!(b.conflicts(129, 0, 8), [28]);
        assert_eq!(b.choices("power@1..2").unwrap(), 96);
        assert_eq!(b.choices("power@3..").unwrap(), 0);
    }
    #[test]
    fn other() {
        assert!(Book::parse("versions a@1 a@1").is_err());
        let b = Book::parse("versions x@1 y@1\nx@1 ! y@1\nx@1 -> y@2").unwrap();
        assert_eq!(b.conflicts(3, 0, 2), [1, 2]);
        assert_eq!(b.conflicts(1, 1, 2), [0]);
    }
}
