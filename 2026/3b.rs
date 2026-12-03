use std::{collections::HashSet, io::BufRead};

fn main() {
  let stdin = std::io::stdin();
  let lines = stdin.lock().lines().map(|r| r.unwrap());

  let trees = lines.enumerate().fold(
    HashSet::new(),
    |mut trees, (y, l)| {
      trees.extend(l.chars().enumerate().filter_map(
        |(x, c)| (c == '#').then_some((x as i64, y as i64)),
      ));
      trees
    },
  );

  let trees = &trees;
  let n = trees
    .iter()
    .flat_map(|(x1, y1)| {
      trees.iter().filter_map(move |(x2, y2)| {
        let (dx, dy) = (x2 - x1, y2 - y1);
        (y1 >= y2
          && x2 > x1
          && trees.contains(&(*x1 - dy, y1 + dx))
          && trees.contains(&(*x2 - dy, y2 + dx)))
        .then_some(((x1, y1), (dx, dy)))
      })
    })
    .count();

  println!("{n}");
}
