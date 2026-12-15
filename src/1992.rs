struct Solution;

impl Solution {
    pub fn find_farmland(mut land: Vec<Vec<i32>>) -> Vec<Vec<i32>> {
        let n = land.len();
        let m = land.first().map_or(0, Vec::len);

        let mut farmlands = vec![];

        for i in 0..n {
            for j in 0..m {
                if land[i][j] == 1 {
                    farmlands.push(Self::one_famrland(&mut land, i, j));
                }
            }
        }

        farmlands
    }

    fn one_famrland(land: &mut [Vec<i32>], i: usize, j: usize) -> Vec<i32> {
        let width = land[i]
            .iter()
            .skip(j)
            .take_while(|&cell| *cell == 1)
            .count();
        let mut height = 0usize;

        land.iter_mut()
            .skip(i)
            .take_while(|row| row[j] == 1)
            .for_each(|row| {
                height += 1;
                row.iter_mut().skip(j).take(width).for_each(|x| *x = 0);
            });

        vec![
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
