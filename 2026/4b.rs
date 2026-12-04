use std::io::BufRead;

fn main() {
  let stdin = std::io::stdin();
  let lines = stdin.lock().lines().map(|r| r.unwrap());

  let barcode = lines.fold(Vec::new(), |mut barcode, l| {
    barcode.extend(l.chars());
    barcode
  });
  let n = (1..)
    .find(|p| {
      barcode
        .chunks(*p)
        .try_fold(vec![None; *p], |insns, c| {
          std::iter::chain(
            c.iter().copied(),
            std::iter::repeat('?'),
          )
          .zip(insns)
          .map(|ip| {
            Some(match ip {
              ('?', ic) => ic,
              (pc, Some(ic)) if ic == pc => Some(pc),
              (pc, None) => Some(pc),
              _ => None?,
            })
          })
          .collect::<Option<Vec<_>>>()
        })
        .is_some()
    })
    .unwrap();

  println!("{n}");
}
