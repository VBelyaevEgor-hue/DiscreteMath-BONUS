#set page(paper: "a4", margin: (left: 2cm, right: 2cm, top: 2cm, bottom: 2.3cm), numbering: "1")
#set text(font: "Libertinus Serif", size: 11pt, lang: "ru")
#set par(justify: true, leading: 0.62em)
#show heading.where(level: 1): it => block(spacing: 1.4em, below: 0.8em)[
  #text(size: 14pt, weight: "bold", fill: rgb("#1a2b49"), it.body)
]
#show heading.where(level: 2): it => block(spacing: 1.1em, below: 0.6em)[
  #text(size: 12pt, weight: "bold", fill: rgb("#243b61"), it.body)
]
#show heading.where(level: 3): it => block(spacing: 0.9em, below: 0.5em)[
  #text(size: 11pt, weight: "bold", fill: rgb("#2d4a77"), it.body)
]
#set document(title: "Дискретная математика. ДЗ №3. Бонусные задачи", author: "Беляев Егор")
#align(center)[
  #text(size: 16pt, weight: "bold")[Дискретная математика: Домашнее задание №3] \
  #v(2mm)
  #text(size: 13pt)[Тема: Формальная логика] \
  #v(1mm)
  Беляев Егор · М3106 · Бонусные задачи · Условие v2-1 · Решение v1.0
]
#line(length: 100%, stroke: 0.6pt + luma(120))
#block(width: 100%, inset: 8pt, fill: rgb("#eef2f8"), radius: 3pt)[
  В задачах A–C приведены доказательства. Файл `check.rs` проверяет конечные примеры из B и C.
  #linebreak()
  *Помощь ИИ.* ChatGPT подготовил доказательства, написал и запустил код на Rust, проверил примеры и оформил текст в Typst.
]
#include "tasks/taskA.typ"
#pagebreak()
#include "tasks/taskB.typ"
#pagebreak()
#include "tasks/taskC.typ"
