use std::collections::HashMap;

fn main() {
  let input = include_str!("../../inputs/day02-1.txt");
  let colors = HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

  let mut current_v = 0i32;
  let mut sum = 0i32;

  for c in input.chars() {
    if c == '\n' {
      break;
    }

    let c_v = colors.get(&c).unwrap();

    if *c_v == current_v {
      sum += 6;
    } else if *c_v < current_v {
      sum += 6 - (current_v - *c_v);
    } else {
      sum += (current_v - *c_v).abs();
    }

    current_v = *c_v;
  }

  println!("{}", sum);
}
