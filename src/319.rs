struct Solution;

impl Solution {
    pub fn bulb_switch(n: i32) -> i32 {
        (n as f64).sqrt() as i32
    }
}

fn main() {
    let n: i32 = 10;
    println!("{}", Solution::bulb_switch(n));
}
