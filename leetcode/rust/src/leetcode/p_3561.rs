// 3561. Resulting String After Adjacent Removals
// ----------------------------------------------

impl Solution {
    pub fn resulting_string(s: String) -> String {
        let mut stack: Vec<char> = vec![];
        s.chars().for_each(|c| {
            if let Some(&v) = stack.last() {
                let a = (v as i32) - 97;
                let b = (c as i32) - 97;
                let d = (a-b).abs();
                if d == 25 || d == 1 {
                    stack.pop();
                } else {
                    stack.push(c);
                }
            } else {
                stack.push(c);
            }
        });

        stack.iter().collect::<String>()
    }
}
