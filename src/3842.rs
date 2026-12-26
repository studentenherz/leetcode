struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut lights = 0u128;

        for bulb in bulbs {
            lights ^= 1u128 << bulb;
        }

        let mut on = vec![];
        let mut i = 0;
        while lights > 0 {
            if lights & 1 != 0 {
                on.push(i);
            }

            i += 1;
            lights >>= 1;
        }

        on
    }
}

fn main() {
    let bulbs = vec![10, 30, 20, 10];
    println!("{:?}", Solution::toggle_light_bulbs(bulbs));
}
