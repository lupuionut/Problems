// 3946. Maximum Number of Items From Sale I
// -----------------------------------------

impl Solution {
    pub fn maximum_sale_items(items: Vec<Vec<i32>>, budget: i32) -> i32 {
        let mut its = vec![];
        for i in 0..items.len() {
            let mut t = 0;
            for j in 0..items.len() {
                if i != j && items[j][0] % items[i][0] == 0 {
                    t += 1;
                }
            }
            its.push((t, items[i][1]));
        }

        fn pick(i: usize, items: &Vec<(i32, i32)>, picked: bool, budget: i32, cache: &mut Vec<Vec<Vec<i32>>>) -> i32 {
            if i == items.len() {
                return 0;
            }
            let mut k = if picked {1} else {0};
            if cache[i][budget as usize][k] != -1 {
                return cache[i][budget as usize][k];
            }

            let mut best = 0;
            let (bonus, cost) = items[i];
            if cost > budget {
                best = best.max(pick(i+1, items, false, budget, cache));
            } else {
                // take this one
                    // already taken, no bonus
                    if picked {
                        best = best.max(1 + pick(i, items, true, budget - cost, cache));
                        best = best.max(1 + pick(i+1, items, true, budget - cost, cache));
                    } else {
                        best = best.max(bonus + 1 + pick(i, items, true, budget - cost, cache));
                        best = best.max(bonus + 1 + pick(i+1, items, true, budget - cost, cache));
                    }
                // skip
                best = best.max(pick(i+1, items, false, budget, cache));
            }
            cache[i][budget as usize][k] = best;
            best
        }
        let mut cache = vec![vec![vec![-1; 2]; (budget+1) as usize]; its.len()];
        pick(0, &its, false, budget, &mut cache)
    }
}
