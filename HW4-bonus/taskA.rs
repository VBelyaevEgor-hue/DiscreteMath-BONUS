// Проверка соответствия аппаратной реализации заданной таблице.
const TABLE: [u8; 16] = [12, 5, 6, 11, 9, 0, 10, 13, 3, 14, 15, 8, 4, 7, 1, 2];
fn inverse(t: &[u8; 16]) -> Option<[u8; 16]> {
    let mut rev = [255; 16];
    for (i, &v) in t.iter().enumerate() {
        if v >= 16 || rev[v as usize] != 255 {
            return None;
        }
        rev[v as usize] = i as u8;
    }
    Some(rev)
}
fn compile(t: &[u8; 16]) -> [u16; 4] {
    let mut lut = [0; 4];
    for (addr, &y) in t.iter().enumerate() {
        for (bit, mem) in lut.iter_mut().enumerate() {
            *mem |= u16::from(y >> bit & 1) << addr;
        }
    }
    lut
}
fn read(lut: &[u16; 4], addr: usize) -> u8 {
    lut.iter()
        .enumerate()
        .fold(0, |y, (i, m)| y | (((m >> addr) & 1) as u8) << i)
}
fn main() {
    let rev = inverse(&TABLE).expect("ожидалась биекция");
    let lut = compile(&TABLE);
    println!("Обратная таблица: {rev:X?}, LUT4: {lut:04X?}");
    for (addr, &y) in TABLE.iter().enumerate() {
        let got = read(&lut, addr);
        assert_eq!(y, got);
        assert_eq!(rev[got as usize] as usize, addr);
        println!("{addr:X} -> {got:X}");
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn roundtrip() {
        let r = inverse(&TABLE).unwrap();
        for i in 0..16 {
            assert_eq!(read(&compile(&TABLE), i), TABLE[i]);
            assert_eq!(TABLE[r[i] as usize] as usize, i)
        }
    }
    #[test]
    fn bad_input() {
        let mut x = TABLE;
        x[0] = x[1];
        assert_eq!(inverse(&x), None);
        x[0] = 16;
        assert_eq!(inverse(&x), None);
    }
}
