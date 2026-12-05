pub fn solve_part_1(input: &String) -> usize
{
    fn get_instruction_count(pattern: &str) -> usize {
        let pattern: Vec<_> = pattern.chars().collect();
        let len = pattern.len();
        
        if pattern.iter()
            .all(|c| *c == '?') {
            return 1;
        }

        'outer: for l in 1..len {
            let mut window = vec!('?'; l);
            for slice in pattern.chunks(l) {
                for i in 0..(l.min(slice.len())) {
                    let vw = window[i];
                    let vs = slice[i];

                    if vs == '?' {continue}
                    if vw == vs {continue}
                    if vw != '?' {continue 'outer}
                    window[i] = vs;
                }
            }

            return l;
        }

        return len;
    }

    return input.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .map(|line| get_instruction_count(line))
        .sum();
}

pub fn solve_part_2(input: &String) -> usize
{
    fn get_instruction_count(pattern: &str) -> usize {
        let pattern: Vec<_> = pattern.chars().collect();
        let len = pattern.len();
        
        if pattern.iter()
            .all(|c| *c == '?') {
            return 1;
        }

        'outer: for l in 1..len {
            let mut window = vec!('?'; l);
            for slice in pattern.chunks(l) {
                for i in 0..(l.min(slice.len())) {
                    let vw = window[i];
                    let vs = slice[i];

                    if vs == '?' {continue}
                    if vw == vs {continue}
                    if vw != '?' {continue 'outer}
                    window[i] = vs;
                }
            }

            return l;
        }

        return len;
    }

    return get_instruction_count(input.lines()
        .map(|line| line.trim())
        .filter(|line| !line.is_empty())
        .collect::<String>().as_str());
}