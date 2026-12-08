// 2256. Minimum Average Difference
// --------------------------------

impl Solution {
    pub fn minimum_average_difference(nums: Vec<i32>) -> i32 {
        let mut ps: Vec<i64> = nums.clone().into_iter().map(|i| {i as i64}).collect();
        for i in 1..nums.len() {
            ps[i] += ps[i-1];
        }

        let mut best = (i64::MAX, -1);
        let n = nums.len();
        for i in 0..n {
            let left = ps[i] / ((i+1) as i64);
            let right = if (i < n - 1) {(ps[n-1] - ps[i]) / (n - i - 1) as i64} else {0};
            let diff = (left - right).abs();
            if best.0 > diff {
                best = (diff, i as i32);
            }
        }

        best.1
    }
}
