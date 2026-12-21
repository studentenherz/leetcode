use std::collections::BTreeSet;

struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut set = BTreeSet::<i32>::new();
        let mut sum = 0i64;

        for i in 0..nums.len() {
            set.clear();
            for num in nums.iter().skip(i) {
                set.insert(*num);
                // SAFETY: The set has something inserted just above
                sum += i64::from(unsafe {
                    *set.last().unwrap_unchecked() - *set.first().unwrap_unchecked()
                });
            }
        }

        sum
    }
}

fn main() {
    let nums: Vec<i32> = vec![1, 3, 3];
    println!("{}", Solution::sub_array_ranges(nums));
}
