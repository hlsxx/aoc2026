use std::collections::HashMap;

fn main() {
  let input = include_str!("../../inputs/day01-1.txt");

  let mut items = HashMap::new();

  for v in input.lines() {
    let num = v.parse::<i32>().unwrap();
    *items.entry(num).or_insert(0) += 1;
  }

  let mut buckets = [i32::MAX; 6];
  for (k, v) in &items {
    if *v < buckets[0] {
      buckets[2] = buckets[1];
      buckets[5] = buckets[4];
      buckets[1] = buckets[0];
      buckets[4] = buckets[3];
      buckets[0] = *v;
      buckets[3] = *k;
    } else if *v < buckets[1] {
      buckets[2] = buckets[1];
      buckets[5] = buckets[4];
      buckets[1] = *v;
      buckets[4] = *k;
    } else if *v < buckets[2] {
      buckets[2] = *v;
      buckets[5] = *k;
    }
  }

  println!("{}", buckets[3] * buckets[4] * buckets[5]);
}
