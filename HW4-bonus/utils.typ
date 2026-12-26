#let tbl(headers, rows) = {
  block(width: 100%, breakable: false, align(center, table(
    columns: headers.len(),
    align: center,
    stroke: 0.4pt + luma(190),
    fill: (x, y) => if y == 0 { rgb("#e8eef6") } else { none },
    inset: (x: 5pt, y: 3pt),
    ..headers.map(h => strong(text(h))),
    ..rows.flatten().map(v => text(v)),
  )))
}
