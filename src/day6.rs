use std::collections::{HashMap, HashSet, VecDeque, hash_map::Entry};

struct Connection {
    id: usize,
    con: Vec<usize>,
}

impl Connection {
    fn parse(input: &str) -> Vec<Connection> {
        input
            .lines()
            .map(|line| {
                let (id, con) = line.split_once('-').unwrap();
                let id = id.parse::<usize>().unwrap();
                let con = con
                    .split(',')
                    .map(|c| c.parse::<usize>().unwrap())
                    .collect();
                Self { id, con }
            })
            .collect()
    }

    fn fill_missing(cons: Vec<Self>) -> Vec<HashSet<usize>> {
        let max = cons.iter().max_by_key(|c| c.id).unwrap().id;
        let mut connections = vec![HashSet::new(); max + 1];
        // fill missing connections
        for connection in cons.into_iter() {
            for c in connection.con {
                connections[connection.id].insert(c);
                connections[c].insert(connection.id);
            }
        }
        connections
    }
}

pub fn part1(input: &str) -> usize {
    let cons = Connection::parse(input);
    let connections = Connection::fill_missing(cons);
    find_middle(&connections)
}

fn find_middle(connections: &[HashSet<usize>]) -> usize {
    // there are missing ids
    let node_count = connections.iter().filter(|cons| !cons.is_empty()).count();
    let side_len = node_count.isqrt();
    let mut middles = HashMap::new();
    for (corner, _) in connections
        .iter()
        .enumerate()
        .filter(|(_, cons)| cons.len() == 2)
    {
        let mut distance = HashMap::new();
        distance.insert(corner, 0);
        let mut queue = VecDeque::new();
        queue.push_back((corner, 0usize));
        while let Some((id, prev_dist)) = queue.pop_front() {
            let dist = prev_dist + 1;
            let next = &connections[id];
            for n in next {
                if let Entry::Vacant(e) = distance.entry(*n) {
                    e.insert(dist);
                    queue.push_back((*n, dist));
                }
            }
        }
        for (possible, _) in distance
            .into_iter()
            .filter(|(_, dist)| *dist == side_len - 1)
        {
            middles
                .entry(possible)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
    }
    // middle is 4 times the distance from corners
    middles
        .into_iter()
        .find(|(_, count)| *count == 4)
        .unwrap()
        .0
}

pub fn part2(
    input: &str,
    pos1: (usize, usize),
    pos2: (usize, usize),
    pos3: (usize, usize),
    searched: usize,
) -> (usize, usize) {
    let cons = Connection::parse(input);
    let connections = Connection::fill_missing(cons);
    let pos = [pos1, pos2, pos3];
    let mut possibles = HashMap::new();
    for (start, pos) in (1..=3).zip(pos) {
        let mut distance = HashMap::new();
        distance.insert(start, 0);
        let mut queue = VecDeque::new();
        queue.push_back((start, 0));
        let dist = loop {
            let (id, dist) = queue.pop_front().unwrap();
            if id == searched {
                break dist;
            }
            let next_dist = dist + 1;
            let next = &connections[id];
            for n in next {
                if let Entry::Vacant(e) = distance.entry(*n) {
                    e.insert(next_dist);
                    queue.push_back((*n, next_dist));
                }
            }
        };
        dbg!(&dist);
        let positions = possible_pos(dist, pos);
        for p in positions.into_iter() {
            possibles
                .entry(p)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
    }
    for pos in possibles.into_iter().filter(|(_pos, count)| *count == 3) {
        dbg!(pos);
    }
    todo!("no unique intersection. probably need to build the graph with positions and transpose")
    //possibles
    //    .into_iter()
    //    .find(|(_pos, count)| *count == 3)
    //    .unwrap()
    //    .0
}

fn possible_pos(dist: usize, (x, y): (usize, usize)) -> HashSet<(usize, usize)> {
    let mut positions = HashSet::new();
    for i in 0..=dist {
        let delta = dist - i;
        let x_sub_i = x.checked_sub(i);
        let x_sub_d = x.checked_sub(delta);
        let y_sub_i = y.checked_sub(i);
        let y_sub_d = y.checked_sub(delta);
        positions.insert((x + i, y + delta));
        positions.insert((x + delta, y + i));
        if let Some(sub) = x_sub_i {
            positions.insert((sub, y + delta));
        }
        if let Some(sub) = x_sub_d {
            positions.insert((sub, y + i));
        }
        if let Some(sub) = y_sub_i {
            positions.insert((x + delta, sub));
        }
        if let Some(sub) = y_sub_d {
            positions.insert((x + i, sub));
        }
        if let Some(x) = x_sub_i
            && let Some(y) = y_sub_d
        {
            positions.insert((x, y));
        }
        if let Some(x) = x_sub_d
            && let Some(y) = y_sub_i
        {
            positions.insert((x, y));
        }
    }
    positions
}

#[cfg(test)]
mod tests {
    use super::*;

    /// ```
    /// 4--9--2
    /// |  |  |
    /// 1--6--5
    /// |  |  |
    /// 3--8--7
    /// ```
    const INPUT: &str = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";

    #[test]
    fn test_part1() {
        assert_eq!(part1(INPUT), 6);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(INPUT, (11, 20), (10, 22), (12, 20), 7), (12, 22));
    }
}
