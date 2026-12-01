use std::collections::HashMap;

pub fn solve_part_1(input: &String) -> i64
{
    let target_count = 3;

    let (_, best) = input.lines()
        .filter_map(|line| line.parse::<i32>().ok())
        .fold((HashMap::new(), vec!()), |(mut freq_map, mut best), id| {
            let freq = *freq_map.get(&id).unwrap_or(&0) + 1;
            freq_map.insert(id, freq);

            for i in 0..best.len() {
                let (curr_id, _) = best[i];

                if curr_id == id {
                    best[i] = (id, freq);
                    best.sort_by(|(_, freq1), (_, freq2)| freq1.cmp(freq2));
                    return (freq_map, best);
                }
            }

            for i in 0..best.len() {
                let (_, curr_freq) = best[i];
                if curr_freq >= freq {
                    if best.len() < target_count {
                        best.insert(i, (id, freq));
                        return (freq_map, best);
                    }
                    else if i > 0 {
                        best.insert(i, (id, freq));
                        return (freq_map, best[1..].to_vec());
                    }
                    else {
                        return (freq_map, best);
                    }
                }
            }

            best.push((id, freq));
            if best.len() <= target_count {
                return (freq_map, best);
            }
            else {
                return (freq_map, best[1..].to_vec());
            }
        });

    return best.into_iter()
        .map(|(id, _)| id as i64)
        .reduce(|id1, id2| id1 * id2)
        .unwrap_or(0);
}

pub fn solve_part_2(input: &String) -> i64
{
    let target_count = 3;

    let freq_map = input.lines()
        .filter_map(|line| line.parse::<i32>().ok())
        .fold(HashMap::new(), |mut freq_map, id| {
            let freq = *freq_map.get(&id).unwrap_or(&0) + 1;
            freq_map.insert(id, freq);
            return freq_map
        });

    let mut freq_list = freq_map.into_iter()
        .map(|(id, freq)| (id as i64, freq as i64))
        .collect::<Vec<_>>();

    freq_list.sort_by(|(_, freq1), (_, freq2)| freq1.cmp(freq2));

    return freq_list.into_iter()
        .take(target_count)
        .map(|(id, _)| id as i64)
        .reduce(|id1, id2| id1 * id2)
        .unwrap_or(0);
}