struct Solution;

impl Solution {
    pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = land.len();
        let m = land.first().map_or(0, Vec::len);

        let mut farmlands = vec![];

        for i in 0..n {
            for j in 0..m {
                if land[i][j] == 1 {
                    farmlands.push(Self::one_farmland(&mut land, i, j).to_vec());
                }
            }
        }

        farmlands
    }

    fn one_farmland(land: &mut [Vec<i32>], i: usize, j: usize) -> [i32; 4] {
        let width = land[i][j..].iter().take_while(|&&cell| cell == 1).count();
        let height = land[i..].iter().take_while(|row| row[j] == 1).count();

        for row in &mut land[i..i + height] {
            row[j..j + width].fill(0);
        }

        [
            i as i32,
            j as i32,
            (i + height - 1) as i32,
            (j + width - 1) as i32,
        ]
    }
}

fn main() {
    let land: Vec<Vec<i32>> = vec![vec![1, 1], vec![0, 0]];
    println!("{:?}", Solution::find_farmland(land));
}
