// Эталон: имя, opcode, funct3, funct7 (если есть), пять выходов.
const SPEC: [(&str, u32, u32, Option<u32>, u8); 8] = [
    ("ADD", 0x33, 0, Some(0), 0b10000),
    ("SUB", 0x33, 0, Some(32), 0b10000),
    ("AND", 0x33, 7, Some(0), 0b10000),
    ("OR", 0x33, 6, Some(0), 0b10000),
    ("ADDI", 0x13, 0, None, 0b10010),
    ("LW", 0x03, 2, None, 0b11010),
    ("SW", 0x23, 2, None, 0b00110),
    ("BEQ", 0x63, 0, None, 0b00001),
];
fn control(word: u32) -> u8 {
    let a = (word >> 4) & 7;
    let bit = |lut: u8| (lut >> a) & 1;
    (bit(0xbb) << 4) | (bit(0x11) << 3) | (bit(0x04) << 2) | (bit(0x07) << 1) | ((a >> 2) as u8)
}
fn verify() {
    for (name, op, f3, f7, expected) in SPEC {
        for hi in 0..128 {
            if f7.is_some() && f7 != Some(hi) {
                continue;
            }
            let word = (hi << 25) | (f3 << 12) | op;
            assert_eq!(control(word), expected, "{name}");
        }
        println!("{name:4} {op:07b} {f3:03b} {expected:05b}");
    }
}
fn main() {
    verify();
    let w = 0x00832283u32;
    let imm = (w as i32) >> 20;
    println!(
        "0x{w:08X}: opcode={:07b}, rd={}, funct3={:03b}, rs1={}, imm={imm}, сигналы={:05b}",
        w & 127,
        (w >> 7) & 31,
        (w >> 12) & 7,
        (w >> 15) & 31,
        control(w)
    );
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn commands() {
        verify();
        assert_eq!(control(0x00832283), 0b11010)
    }
    #[test]
    fn all_addresses() {
        for a in 0..8 {
            let x = a & 4 != 0;
            let y = a & 2 != 0;
            let z = a & 1 != 0;
            let bits = [!y || z, !y && !z, !x && y && !z, !(x || y && z), x];
            assert_eq!(
                control(a << 4),
                bits.into_iter().fold(0, |m, b| 2 * m + u8::from(b))
            );
        }
    }
}
