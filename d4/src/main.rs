use str_chunks::ImplStrChunks;

fn main() {
    let input: String = include_str!("../input.txt").lines().collect();

    let mut total_instructions = 0;

    for repeat_length in 1..=input.len() {
        let char_lines: Vec<Vec<char>> = input
            .as_str()
            .str_chunks(repeat_length)
            .map(|s| s.chars().collect())
            .collect();

        let mut all_columns_work = true;
        for col in 0..repeat_length {
            let non_q: Vec<char> = char_lines
                .iter()
                .filter_map(|l| l.iter().nth(col).map(|c| (*c != '?').then_some(*c)))
                .flatten()
                .collect();

            if non_q.len() < 2 {
                continue;
            }

            let first = non_q[0];
            if non_q.iter().all(|a| first == *a) {
                continue;
            } else {
                all_columns_work = false;
                break;
            }
        }

        if all_columns_work {
            total_instructions += repeat_length;
            break;
        }
    }

    println!("Total instructions: {total_instructions:?}");
}
