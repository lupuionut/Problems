// 2301. Match Substring After Replacement
// ---------------------------------------

use std::collections::HashSet;
impl Solution {
    pub fn match_replacement(s: String, sub: String, mappings: Vec<Vec<char>>) -> bool {
        let mut maps: HashSet<(char, char)> = HashSet::new();
        for i in 0..mappings.len() {
            maps.insert((mappings[i][0], mappings[i][1]));
        }
        let n = sub.len();
        for i in 0..s.len() - n + 1 {
            let mut diffs = HashSet::new();
            let t = &s[i..i+n];
            let mut it = t.chars().zip(sub.chars());
            while let Some((x, y)) = it.next() {
                if x != y {
                    diffs.insert((y,x));
                }
            }
            let mut ans = true;
            for v in diffs.iter() {
                if !maps.contains(&v) {
                    ans = false;
                    break;
                } 
            }
            if ans == true {
                return true;
            }
        }
        false
    }
}
