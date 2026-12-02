use std::io::BufRead;

fn main() {
  let stdin = std::io::stdin();
  let mut lines = stdin.lock().lines().map(|r| r.unwrap());

  let program = lines.next().expect("program");
  let insns = program.chars().map(|c| {
    "roygbv".chars().position(|r| r == c).expect("pos")
  });

  let n =
    insns.fold(0, |n, d| n + (d + 11 - n % 6) % 6 + 1);

  println!("{}", n);
}
