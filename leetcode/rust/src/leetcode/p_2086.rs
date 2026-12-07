// 2086. Minimum Number of Food Buckets to Feed the Hamsters
// ---------------------------------------------------------

impl Solution {
    pub fn minimum_buckets(hamsters: String) -> i32 {
        let mut c = hamsters.chars().collect::<Vec<char>>();
        let mut cache = vec![vec![Some(-1); 6]; c.len()];

        fn minim(a: Option<i32>, b: Option<i32>) -> Option<i32> {
            if let Some(v0) = a {
                if let Some(v1) = b {
                    return Some(v0.min(v1));
                } else {
                    return None;
                }
            }
            None 
        }

        fn adaug(a: Option<i32>, b: Option<i32>) -> Option<i32> {
            if let Some(v0) = a {
                if let Some(v1) = b {
                    return Some(v0+v1);
                } else {
                    return None;
                }
            }
            None 
        }
        fn dp(i: usize, c: &mut Vec<char>, cache: &mut Vec<Vec<Option<i32>>>) -> Option<i32> {
            if i >= c.len() {
                return Some(0);
            }
            if c[i] != 'H' {
                return dp(i+1, c, cache);
            }
            let mut idx = 0;
            if i >= 1 && c[i-1] == 'b' {
                idx |= (1 << 2);
            }
            if i < c.len() - 1 && c[i+1] == 'b' {
                idx |= (1 << 0);
            }

            if let Some(v) = cache[i][idx] {
                if v != -1 {
                    return cache[i][idx];
                }
            } else {
                return None;
            }

            let mut best = Some(i32::MAX);
            if i >= 1 {
                if c[i-1] == '.' {
                    c[i-1] = 'b';
                    best = minim(best, adaug(Some(1), dp(i+1, c, cache)));
                    c[i-1] = '.';
                } else if c[i-1] == 'b' {
                    best = minim(best, dp(i+1, c, cache));
                }
            }
            if i < c.len() - 1 {
                if c[i+1] == '.' {
                    c[i+1] = 'b';
                    best = minim(best, adaug(Some(1), dp(i+1, c, cache)));
                    c[i+1] = '.';
                } else if c[i+1] == 'b' {
                    best = minim(best, dp(i+1, c, cache));
                }
            } 
            if let Some(v) = best {
                if v == i32::MAX {
                    cache[i][idx] = None;
                    return None;
                }
            }
            
            cache[i][idx] = best;
            best
        }

        if let Some(v) = dp(0, &mut c, &mut cache) {
            return v;
        }
        -1
    }
}
