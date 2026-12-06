fn main() {
  let input = include_str!("../../inputs/day04-1.txt");
  let lines: Vec<&str> = input.lines().collect();

  let mut sum = 0;

  for line in lines {
    for len in 1..=line.len() {
      let mut buckets: Vec<Option<u8>> = vec![None; len];
      let mut is_valid = true;

      for (i, c) in line.bytes().enumerate() {
        if c == b'?' {
          continue;
        }

        let pos = i % len;

        match buckets[pos] {
          None => buckets[pos] = Some(c),
          Some(prev) if prev == c => {}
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
  }

  println!("{sum}");
}
