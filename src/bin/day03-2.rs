fn main() {
  let input = include_str!("../../inputs/day03-1.txt");

  let lines: Vec<&str> = input.lines().collect();
  let (h, w) = (lines.len() as i32, lines[0].len() as i32);

  let items: Vec<u8> = lines.iter().flat_map(|line| line.bytes()).collect();
  let index = |r: i32, c: i32| (r * w + c) as usize;
  let hashtags: Vec<(i32, i32)> = (0..h)
    .flat_map(|r| (0..w).map(move |c| (r, c)))
    .filter(|&(r, c)| items[index(r, c)] == b'#')
    .collect();

  let is_hashtag =
    |r: i32, c: i32| r >= 0 && r < h && c >= 0 && c < w && items[index(r, c)] == b'#';

  let mut cnt = 0;

  for i in 0..hashtags.len() {
    for j in i + 1..hashtags.len() {
      let (r1, c1) = hashtags[i];
      let (r2, c2) = hashtags[j];

      let dr = r2 - r1;
      let dc = c2 - c1;

      for mul in [-1, 1] {
        let r3 = r1 - mul * dc;
        let c3 = c1 + mul * dr;
        let r4 = r2 - mul * dc;
        let c4 = c2 + mul * dr;

        if is_hashtag(r3, c3) && is_hashtag(r4, c4) {
          cnt += 1;
        }
      }
    }
  }

  println!("{}", cnt / 4);
}
