fn main() {
  let input = include_str!("../../inputs/day04-2.txt");
  let bytes: Vec<u8> = input.lines().flat_map(|line| line.bytes()).collect();

  let mut sum = 0;

  for len in 1..=bytes.len() {
    let mut buckets: Vec<Option<u8>> = vec![None; len];
    let mut is_valid = true;

    for (i, c) in bytes.iter().enumerate() {
      if *c == b'?' {
        continue;
      }

      let pos = i % len;

      match buckets[pos] {
        None => buckets[pos] = Some(*c),
        Some(prev) if prev == *c => {}
        Some(_) => {
          is_valid = false;
          break;
        }
      }
    }

    if is_valid {
      sum += len;
      break;
    }
  }

  println!("{sum}");
}
