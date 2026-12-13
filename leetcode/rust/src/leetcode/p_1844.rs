// 1844. Replace All Digits with Characters
// ----------------------------------------

impl Solution {
    pub fn replace_digits(s: String) -> String {
        fn shift(c: char, i: char) -> char {
            let c = ((c as usize - 97) + (i as usize - 48)) % 26;
            char::from_u32(97 + c as u32).unwrap()
        }
        let s = s.chars().collect::<Vec<char>>();
        let mut ans = vec![];

        for i in 0..s.len() {
            if i % 2 == 1 {
                ans.push(shift(s[i-1], s[i]));
            } else {
                ans.push(s[i]);
            }
        }
        ans.iter().collect::<String>()
    }
}
