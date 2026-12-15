struct Solution;

impl Solution {
    pub fn count_pyramids(mut grid: Vec<Vec<i32>>) -> i32 {
        let n = grid.len();
        let m = grid[0].len();

        for i in 0..n {
            for j in 1..m {
                grid[i][j] += grid[i][j - 1];
            }
        }

        let mut ans = 0;
        for i in 0..(n - 1) {
            for j in 1..(m - 1) {
                if grid[i][j] - grid[i][j - 1] == 1 {
                    for k in (i + 1)..n {
                        let d = k - i;
                        let low = if j >= d + 1 { grid[k][j - d - 1] } else { 0 };
                        if j + d < m && grid[k][j + d] - low == 2 * d as i32 + 1 {
                            ans += 1;
                        } else {
                            break;
                        }
                    }
                }
            }
        }

        for i in 1..n {
            for j in 1..(m - 1) {
                if grid[i][j] - grid[i][j - 1] == 1 {
                    for k in (0..=(i - 1)).rev() {
                        let d = i - k;
                        let low = if j >= d + 1 { grid[k][j - d - 1] } else { 0 };
                        if j + d < m && grid[k][j + d] - low == 2 * d as i32 + 1 {
                            ans += 1;
                        } else {
                            break;
                        }
                    }
                }
            }
        }

        ans
    }
}

fn main() {
    let grid: Vec<Vec<i32>> = vec![vec![0, 1, 1, 0], vec![1, 1, 1, 1]];
    println!("{}", Solution::count_pyramids(grid));
}
