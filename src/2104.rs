struct Solution;

impl Solution {
    pub fn sub_array_ranges(nums: Vec<i32>) -> i64 {
        let mut sum = 0i64;

        let mut stack = Vec::<usize>::new();

        // First less or equal to the right
        let mut first_leq = vec![0usize; nums.len()];
        for i in 0..nums.len() {
            while let Some(prev) = stack.last()
                && nums[i] <= nums[*prev]
            {
                first_leq[*prev] = i;
                stack.pop();
            }
            stack.push(i);
        }
        while let Some(prev) = stack.last() {
            first_leq[*prev] = nums.len();
            stack.pop();
        }

        // Now back
        for i in (0..nums.len()).rev() {
            while let Some(prev) = stack.last()
                && nums[i] < nums[*prev]
            {
                // SAFETY: we checked there is a value already
                let prev = unsafe { stack.pop().unwrap_unchecked() };
                let narrays = (first_leq[prev] as i64 - prev as i64) * (prev as i64 - i as i64);
                sum -= i64::from(nums[prev]) * narrays;
            }
            stack.push(i);
        }
        while let Some(prev) = stack.pop() {
            let narrays = (first_leq[prev] as i64 - prev as i64) * (prev as i64 + 1_i64);

            sum -= i64::from(nums[prev]) * narrays;
        }

        let mut first_geq = vec![0usize; nums.len()];
        for i in 0..nums.len() {
            while let Some(prev) = stack.last()
                && nums[i] >= nums[*prev]
            {
                first_geq[*prev] = i;
                stack.pop();
            }
            stack.push(i);
        }
        while let Some(prev) = stack.last() {
            first_geq[*prev] = nums.len();
            stack.pop();
        }

        // Now back
        for i in (0..nums.len()).rev() {
            while let Some(prev) = stack.last()
                && nums[i] > nums[*prev]
            {
                // SAFETY: we checked there is a value already
                let prev = unsafe { stack.pop().unwrap_unchecked() };
                let narrays = (first_geq[prev] as i64 - prev as i64) * (prev as i64 - i as i64);
                sum += i64::from(nums[prev]) * narrays;
            }
            stack.push(i);
        }
        while let Some(prev) = stack.pop() {
            let narrays = (first_geq[prev] as i64 - prev as i64) * (prev as i64 + 1_i64);
            sum += i64::from(nums[prev]) * narrays;
        }

        sum
    }
}

fn main() {
    let nums: Vec<i32> = vec![4, -2, -3, 4, 1];
    println!("{}", Solution::sub_array_ranges(nums));
}
