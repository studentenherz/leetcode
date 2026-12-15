struct Solution;

impl Solution {
    fn count<'a, I>(it: I) -> i32
    where
        I: ExactSizeIterator<Item = &'a Vec<i32>> + Clone,
    {
        let mut ans = 0;
        let n = it.len();
        let m = it.clone().next().map_or(0, Vec::len);
        for (i, row) in it.clone().take(n - 1).enumerate() {
            for j in 1..(m - 1) {
                if row[j] - row[j - 1] == 1 {
                    ans += (1..)
                        .zip(it.clone().skip(i + 1))
                        .take_while(|&(d, row)| {
                            let low = if j > d { row[j - d - 1] } else { 0 };
                            j + d < m && row[j + d] - low == 2 * d as i32 + 1
                        })
                        .count() as i32;
                }
            }
        }

        ans
    }

    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let m = grid[0].len();

        for row in &mut grid {
            for j in 1..m {
                row[j] += row[j - 1];
            }
        }

        Self::count(grid.iter()) + Self::count(grid.iter().rev())
    }
}

fn main() {
    let grid: Vec<Vec<i32>> = vec![vec![0, 1, 1, 0], vec![1, 1, 1, 1]];
    println!("{}", Solution::count_pyramids(grid));
}
