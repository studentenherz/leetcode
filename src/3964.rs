struct Solution;

impl Solution {
    pub fn min_lights(lights: Vec<i32>) -> i32 {
        let n = lights.len();
        let mut lamps = vec![0; n];
        for (i, v) in lights.into_iter().enumerate() {
            if v > 0 {
                lamps[i.saturating_sub(v as usize)] += 1;
                let thru = i + 1 + v as usize;

                if thru < n {
                    lamps[thru] -= 1;
                }
            }
        }

        for i in 1..n {
            lamps[i] += lamps[i - 1];
        }

        let mut i = 0;
        let mut lights = 0;
        while i < n {
            if lamps[i] > 0 {
                i += 1;
            } else {
                lights += 1;
                i += 3;
            }
        }

        lights
    }
}

fn main() {
    let lights: Vec<i32> = vec![0, 0, 0, 2, 0];
    println!("{}", Solution::min_lights(lights));
}
