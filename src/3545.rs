struct Solution;

impl Solution {
    pub fn min_deletion(s: String, k: i32) -> i32 {
        let mut count = [0i32; 26];

        // SAFETY: it is ensured that the string contains only lowercase English letters
        for c in s.bytes() {
            count[usize::from(c - b'a')] += 1;
        }

        count.sort_unstable();

        count.iter().rev().skip(k as usize).sum()
    }
}

fn main() {
    let s: String = "abc".to_string();
    let k: i32 = 2;
    println!("{}", Solution::min_deletion(s, k));
}
