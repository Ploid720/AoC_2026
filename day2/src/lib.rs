use std::collections::HashMap;

pub fn solve_part_1(input: &String) -> i64
{
    let start = 'r';
    let order = "roygbv";
    let order_len = order.len() as i64;

    let ind_lut: HashMap<_, _> = order.chars()
        .enumerate()
        .map(|(c, i)| (i, c))
        .collect();

    let dist_lut: HashMap<_, _> = ind_lut.iter()
        .flat_map(|(sc, si)| ind_lut.iter()
            .map(move |(ec, ei)| {
                let mut dist = (*ei as i64) - (*si as i64);
                if dist <= 0 {
                    dist += order_len;
                }
                return ((*sc, *ec), dist);
            }))
        .collect();

    return input.chars()
        .fold((start, 0), |(curr, total), c|
            (c, total + dist_lut.get(&(curr, c)).unwrap_or(&0))
        ).1;
}

pub fn solve_part_2(input: &String) -> i64
{
    let start = 'r';
    let order = "roygbv";
    let order_len = order.len() as i64;

    let ind_lut: HashMap<_, _> = order.chars()
        .enumerate()
        .map(|(c, i)| (i, c))
        .collect();

    let check_order_lut: HashMap<_, _> = ind_lut.iter()
        .map(|(sc, si)| {
            let mut order: Vec<_> = ind_lut.iter()
                .map(move |(ec, ei)| {
                    let mut dist = (*ei as i64) - (*si as i64);
                    if dist <= 0 {
                        dist += order_len;
                    }
                    return (*ec, dist);
                })
                .collect();
            
            order.sort_by(|(_, dist1), (_, dist2)| dist2.cmp(dist1));

            return (*sc, order);
        })
        .collect();

    let mut stacks = input.chars()
        .fold(HashMap::new(), |mut map, c| {
            let freq = map.get(&c).unwrap_or(&0) + 1;
            map.insert(c, freq);
            return map;
        });

    let mut curr = start;
    let mut total = 0;
    'outer: loop {
        for (c, dist) in check_order_lut.get(&curr).unwrap() {
            match stacks.get(c) {
                Some(left) => {
                    curr = *c;
                    total += dist;
                    let left = left - 1;
                    if left > 0 {
                        stacks.insert(*c, left);
                    }
                    else {
                        stacks.remove(c);
                    }
                    continue 'outer;
                }
                None => {}
            }
        }

        return total;
    }
}