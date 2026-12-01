use std::{collections::HashMap, io::BufRead};

fn main() {
  let stdin = std::io::stdin();
  let lines = stdin.lock().lines().map(|r| r.unwrap());

  let ids = lines
    .map(|l| l.parse::<u64>().expect("num"))
    .collect::<Vec<_>>();

  let freq =
    ids.iter().fold(HashMap::new(), |mut freq, q| {
      *freq.entry(*q).or_insert(0) += 1;
      freq
    });

  let mut fp = freq.into_iter().collect::<Vec<_>>();
  fp.sort_by_key(|(_, count)| *count);
  let n = fp
    .iter()
    .map(|(id, _)| *id)
    .rev()
    .take(3)
    .product::<u64>();

  println!("{}", n);
}
