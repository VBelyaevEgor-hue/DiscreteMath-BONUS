const DATA: [f64; 5] = [0.4, 0.8, 0.2, 0.9, 0.7];
fn terms(x: f64) -> [f64; 3] {
    let t = ((x - 0.1) * 5.).clamp(0., 4.);
    let i = (t as usize).min(3);
    let smoke = DATA[i] + (DATA[i + 1] - DATA[i]) * (t - i as f64);
    [(1. - 2. * x).max(0.), smoke, (2. * x - 1.).max(0.)]
}
fn aggregate([a, b, c]: [f64; 3], y: f64) -> f64 {
    let clip = |h: f64, z: f64| z.max(0.).min(h);
    clip(a, 1. - y / 25.)
        .max(clip(b, 1. - (y - 50.).abs() / 25.))
        .max(clip(c, (y - 75.) / 25.))
}
fn output([a, b, c]: [f64; 3]) -> (f64, f64) {
    let area = |h: f64| 25. * h * (1. - h / 2.);
    let moment = |h: f64| 625. * (1. - (1. - h).powi(3)) / 6.;
    let center = (moment(a) + 100. * area(b) + 100. * area(c) - moment(c))
        / (area(a) + 2. * area(b) + area(c));
    // Если максимум разрывный, берём середину самого левого плато.
    let peak = if a >= b && a >= c {
        12.5 * (1. - a)
    } else if b >= c {
        50.
    } else {
        100. - 12.5 * (1. - c)
    };
    (center, peak)
}
fn main() -> Result<(), String> {
    let mut inputs = vec![];
    for arg in std::env::args().skip(1) {
        let x = arg.parse::<f64>().map_err(|_| "ожидалось число")?;
        if !(0.0..=1.0).contains(&x) {
            return Err("нужно 0 ≤ x ≤ 1".into());
        }
        inputs.push(x)
    }
    if inputs.is_empty() {
        inputs = vec![0.1, 0.9]
    }
    for x in inputs {
        let t = terms(x);
        let (center, peak) = output(t);
        println!(
            "x={x}, степени {t:.4?}, выход при y=0,25,50,75,100: {:.4?}",
            [0., 25., 50., 75., 100.].map(|y| aggregate(t, y))
        );
        println!("Центр = {center:.5}%, максимум = {peak:.5}%");
    }
    Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn calibration_and_cuts() {
        let rows = [0.1, 0.3, 0.5, 0.7, 0.9].map(terms);
        for (i, t) in rows.iter().enumerate() {
            assert!((t[1] - DATA[i]).abs() < 1e-12);
            for j in 0..3 {
                let rec = rows
                    .iter()
                    .map(|r| r[j])
                    .filter(|&v| v <= t[j])
                    .fold(0., f64::max);
                assert_eq!(rec, t[j]);
            }
        }
    }
    #[test]
    fn quadrature() {
        for k in 0..=100 {
            let t = terms(k as f64 / 100.);
            let (center, peak) = output(t);
            let (mut a, mut m) = (0., 0.);
            for i in 0..10000 {
                let y = (i as f64 + 0.5) / 100.;
                let h = aggregate(t, y);
                a += h;
                m += h * y;
            }
            assert!((m / a - center).abs() < 0.00001);
            assert!((aggregate(t, peak) - t.into_iter().fold(0., f64::max)).abs() < 1e-12);
        }
    }
}
