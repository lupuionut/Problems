// 3884. First Matching Character From Both Ends
// ---------------------------------------------

impl Solution {
    pub fn first_matching_index(s: String) -> i32 {
        let mut s = s.chars().collect::<Vec<_>>();
        let n = s.len();
        for i in 0..(n/2 + 1) {
            if s[i] == s[n - i - 1] {
                return i as i32;
            }
        }
        -1
    }
}
