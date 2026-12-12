// 3732. Maximum Product of Three Elements After One Replacement
// -------------------------------------------------------------

impl Solution {
    pub fn max_product(nums: Vec<i32>) -> i64 {
        let mut best: Vec<i64> = nums.clone().iter().map(|x| x.abs() as i64).collect();
        best.sort();
        if let Some(a) = best.pop() {
            if let Some(b) = best.pop() {
                return a * b * 100_000;
            }
        }
        -1
    }
}
