struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut sum = 0i64;

        let next_le = Self::next_where(&nums, i32::le);
        let prev_lt = Self::prev_where(&nums, i32::lt);
        let next_ge = Self::next_where(&nums, i32::ge);
        let prev_gt = Self::prev_where(&nums, i32::gt);

        for i in 0..nums.len() {
            let left_max = prev_lt[i].map_or(i + 1, |p| i - p);
            let right_max = next_le[i].unwrap_or(nums.len()) - i;
            let count_max = (left_max * right_max) as i64;

            let left_min = prev_gt[i].map_or(i + 1, |p| i - p);
            let right_min = next_ge[i].unwrap_or(nums.len()) - i;
            let count_min = (left_min * right_min) as i64;

            sum += i64::from(nums[i]) * (count_max - count_min);
        }

        sum
    }

    fn next_where(nums: &[i32], cmp: impl Fn(&i32, &i32) -> bool) -> Vec<Option<usize>> {
        Self::first_occurence(nums.iter().copied().enumerate(), cmp)
    }

    fn prev_where(nums: &[i32], cmp: impl Fn(&i32, &i32) -> bool) -> Vec<Option<usize>> {
        Self::first_occurence(nums.iter().copied().enumerate().rev(), cmp)
    }

    fn first_occurence(
        nums: impl ExactSizeIterator<Item = (usize, i32)>,
        cmp: impl Fn(&i32, &i32) -> bool,
    ) -> Vec<Option<usize>> {
        let mut stack = Vec::<(usize, i32)>::new();
        let mut result = vec![None; nums.len()];

        for (i, num) in nums {
            while let Some((prev, _)) = stack.pop_if(|(_, prev_num)| cmp(prev_num, &num)) {
                result[prev] = Some(i);
            }
            stack.push((i, num));
        }

        result
    }
}

fn main() {
    let nums: Vec<i32> = vec![4, -2, -3, 4, 1];
    println!("{}", Solution::sub_array_ranges(nums));
}
