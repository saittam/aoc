use std::{collections::HashSet, io::BufRead};

fn main() {
  let stdin = std::io::stdin();
  let mut lines = stdin.lock().lines().map(|r| r.unwrap());
  let input = lines.next().expect("input");

  let mut rem = input.as_str();
  let buttons: Vec<Box<dyn Fn(u64) -> u64>> =
    std::iter::from_fn(|| {
      let (p, r) = rem.split_once(']')?;
      rem = r;
      Some(
        p.trim_start().strip_prefix('[').expect("bracket"),
      )
    })
    .map(|b| {
      let f: Box<dyn Fn(u64) -> u64> = if b == "oct" {
        Box::new(|i| {
          std::iter::successors(Some(i), |i| Some(i >> 3))
            .take_while(|i| *i > 0)
            .map(|i| i & 7)
            .fold((0, 1), |(o, p), d| (o + d * p, p * 10))
            .0
        })
      } else if b == "bksp" {
        Box::new(|i| i / 10)
      } else if let Some(n) = b.strip_prefix("*") {
        let n = n.parse::<u64>().expect("num");
        Box::new(move |i| i * n)
      } else if let Some(n) = b.strip_prefix("/") {
        let n = n.parse::<u64>().expect("num");
        Box::new(move |i| i / n)
      } else if let Some((a, b)) = b.split_once("->") {
        let a = a.parse::<u64>().expect("num");
        let b = b.parse::<u64>().expect("num");
        Box::new(move |i| {
          if i == 0 && a == 0 {
            b
          } else {
            std::iter::successors(Some(i), |i| Some(i / 10))
              .take_while(|i| *i > 0)
              .map(|i| i % 10)
              .map(|d| if d == a { b } else { d })
              .fold((0, 1), |(o, p), d| (o + d * p, p * 10))
              .0
          }
        })
      } else {
        let n = b.parse::<u64>().expect("num");
        Box::new(move |i| i * 10 + n)
      };
      f
    })
    .collect::<Vec<_>>();

  let buttons = &buttons;
  let n = buttons
    .iter()
    .flat_map(|b1| {
      buttons.iter().flat_map(move |b2| {
        buttons.iter().map(move |b3| [b1, b2, b3])
      })
    })
    .map(|b| b.iter().fold(0, |v, b| b(v)))
    .collect::<HashSet<_>>()
    .iter()
    .sum::<u64>();

  println!("{n}");
}
