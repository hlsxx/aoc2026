use std::collections::HashMap;

fn main() {
  let input = include_str!("../../inputs/day02-1.txt");
  let colors = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

  let mut current_v = 0i32;
  let mut sum = 0i32;

  let mut cnt = HashMap::from([('r', 0), ('o', 0), ('y', 0), ('g', 0), ('b', 0), ('v', 0)]);
  for c in input.chars() {
    if c == '\n' {
      break;
    }

    *cnt.get_mut(&c).unwrap() += 1;
  }

  while cnt.values().any(|&v| v > 0) {
    let next = cnt
      .iter()
      .filter(|(_, v)| **v > 0)
      .max_by_key(|(c, _)| {
        let c_v = colors.get(c).unwrap();

        if *c_v == current_v {
          6
        } else if *c_v < current_v {
          6 - (current_v - *c_v)
        } else {
          (current_v - *c_v).abs()
        }
      })
      .map(|(c, _)| *c)
      .unwrap();

    let c_v = colors.get(&next).unwrap();

    if *c_v == current_v {
      sum += 6;
    } else if *c_v < current_v {
      sum += 6 - (current_v - *c_v);
    } else {
      sum += (current_v - *c_v).abs();
    }

    current_v = *c_v;
    *cnt.get_mut(&next).unwrap() -= 1;
  }

  println!("{}", sum);
}
