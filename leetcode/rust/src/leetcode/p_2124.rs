// 2124. Check if All A's Appears Before All B's
// ---------------------------------------------

impl Solution {
    pub fn check_string(s: String) -> bool {
        let mut ans = true;
        let mut b = false;
        s.chars().for_each(|c| {
            if b == true && c == 'a' {
                ans = false;
            } else if c == 'b' {
                b = true;
            }
        });
        ans
    }
}
