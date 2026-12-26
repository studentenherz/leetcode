struct Solution;

impl Solution {
    pub fn flip_lights(n: i32, presses: i32) -> i32 {
        if presses == 0 {
            return 1;
        }

        let ops: [u8; 4] = [0b1111, 0b0101, 0b1010, 0b0001];
        let combs: [Vec<u8>; 5] = [
            vec![],
            vec![0b0001, 0b0010, 0b0100, 0b1000],
            vec![0b0011, 0b0101, 0b1001, 0b0110, 0b1010, 0b1100],
            vec![0b0111, 0b1011, 0b1101, 0b1110],
            vec![0b1111],
        ];

        let mask: u8 = (1 << n.min(4)) - 1;
        let mut nums = [0; 16];

        for i in (presses & 1)..=presses.min(4) {
            for x in combs[i as usize].iter() {
                let mut num = 0;
                for k in 0u8..4 {
                    if x & (1 << k) != 0 {
                        num ^= ops[usize::from(k)];
                    }
                }
                nums[usize::from(num & mask)] = 1;
            }
        }

        nums.into_iter().sum()
    }
}

fn main() {
    let n: i32 = 1;
    let presses: i32 = 1;
    println!("{}", Solution::flip_lights(n, presses));
}
