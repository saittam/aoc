use std::io::BufRead;

fn main() {
  let stdin = std::io::stdin();
  let mut lines = stdin.lock().lines().map(|r| r.unwrap());

  let program = lines.next().expect("program");
  let insns = program.chars().map(|c| {
    "roygbv".chars().position(|r| r == c).expect("pos")
  });

  let freq = insns.fold([0usize; 6], |mut freq, i| {
    freq[i] += 1;
    freq
  });

  let n = (1..=6).map(|i| i % 6).rev().fold(0, |n, i| {
    n + (freq[i] * 6).saturating_sub((n + 6 - i) % 6)
  });

  println!("{n}");
}
