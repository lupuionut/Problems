// 2295. Replace Elements in an Array
// ----------------------------------

use std::collections::HashMap;
impl Solution {
    pub fn array_change(nums: Vec<i32>, operations: Vec<Vec<i32>>) -> Vec<i32> {
        let mut replacement: HashMap<i32, Vec<i32>> = HashMap::new(); 
        for o in operations {
            let mut t = None;
            if let Some(val) = replacement.get(&o[0]) {
                t = Some(val.clone());
            }
            if let Some(val) = t {
                replacement.entry(o[1]).and_modify(|v| {for &t in &val {v.push(t)}}).or_insert(val);
                replacement.remove(&o[0]);
            } else {
                replacement.entry(o[1]).and_modify(|v| {v.push(o[0])}).or_insert(vec![o[0]]);
            }
        }

        let mut keys = [-1; 1_000_001];
        for (key, val) in replacement {
            for v in val {
                keys[v as usize] = key;
            } 
        }

        let mut ans = nums.clone();
        for i in 0..ans.len() {
            if keys[ans[i] as usize] != -1 {
                ans[i] = keys[ans[i] as usize];
            }
        }

        ans
    }
}
