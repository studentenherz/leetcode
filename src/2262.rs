struct Solution;

impl Solution {
    pub fn appeal_sum(s: String) -> i64 {
        let mut sum = 0i64;
        // It is said that the string consists only of English lowercase characters
        let mut prevs = [None; 26];

        for (i, c) in s.bytes().enumerate() {
            let c = usize::from(c - b'a');
            let prev = prevs[c].unwrap_or(-1i64);
            sum += (i as i64 - prev) * (s.len() - i) as i64;
            prevs[c] = Some(i as i64);
        }

        sum
    }
}

fn main() {
    let s: String = "abbca".to_string();
    println!("{}", Solution::appeal_sum(s));
}
