use std::collections::HashSet;

pub fn solve_part_1(input: &String) -> u64
{
    let trees: HashSet<_> = input.lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .map(move |(x, _)| (x, y)))
        .collect();

    let max_x = trees.iter()
        .map(|(x, _)| *x)
        .max()
        .unwrap_or(0);
    let max_y = trees.iter()
        .map(|(_, y)| *y)
        .max()
        .unwrap_or(0);

    let mut total = 0;
    for (x, y, size) in trees.iter()
        .flat_map(|(x, y)| (1..=((max_x - x).min(max_y - y)))
            .map(move |size| (*x, *y, size))) {
        if trees.contains(&(x + size, y))
        && trees.contains(&(x, y + size))
        && trees.contains(&(x + size, y + size)) {
            total += 1;
        }
    }

    return total;
}

pub fn solve_part_2(input: &String) -> u64
{
    let trees: HashSet<_> = input.lines()
        .enumerate()
        .flat_map(|(y, line)| line.chars()
            .enumerate()
            .filter(|(_, c)| *c == '#')
            .map(move |(x, _)| (x as isize, y as isize)))
        .collect();

    let max_x = *trees.iter()
        .map(|(x, _)| x)
        .max()
        .unwrap_or(&0);
    let max_y = *trees.iter()
        .map(|(_, y)| y)
        .max()
        .unwrap_or(&0);

    let mut total = 0;
    for (x, y, size) in trees.iter()
        .flat_map(|(x, y)| (1..=((max_x - x).max(max_y - y)))
            .map(move |size| (*x, *y, size))) {
        for off in 0..size {
            if trees.contains(&(x + size - off, y + off))
            && trees.contains(&(x + size - off - off, y + size))
            && trees.contains(&(x - off, y + size - off)) {
                total += 1;
            }
        }
    }

    return total;
}