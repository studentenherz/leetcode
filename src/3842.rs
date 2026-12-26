struct Solution;

impl Solution {
    pub fn toggle_light_bulbs(bulbs: Vec<i32>) -> Vec<i32> {
        let mut lights = [false; 101];

        for bulb in bulbs {
            lights[bulb as usize] = !lights[bulb as usize];
        }

        lights
            .into_iter()
            .enumerate()
            .filter_map(|(i, on)| if on { Some(i as i32) } else { None })
            .collect()
    }
}

fn main() {
    let bulbs = vec![100, 100, 100];
    println!("{:?}", Solution::toggle_light_bulbs(bulbs));
}
