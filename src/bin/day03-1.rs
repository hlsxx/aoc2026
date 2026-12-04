fn main() {
  let input = include_str!("../../inputs/day03-1.txt");

  let lines: Vec<&str> = input.lines().collect();
  let (h, w) = (lines.len(), lines[0].len());

  let items: Vec<u8> = lines.iter().flat_map(|line| line.bytes()).collect();
  let index = |r, c| r * w + c;
  let mut cnt = 0;

  for r in 0..h {
    for c in 0..w {
      for s in 1.. {
        if r + s >= w || c + s >= h {
          break;
        }

        let corners: [u8; 4] = [
          items[index(r, c)],
          items[index(r + s, c)],
          items[index(r, c + s)],
          items[index(r + s, c + s)],
        ];

        if corners.iter().all(|v| *v == b'#') {
          cnt += 1;
        }
      }
    }
  }

  println!("{cnt}");
}
