use std::collections::{HashMap, HashSet, VecDeque};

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
}

pub fn part1(input: &str) -> usize {
    let cons = Connection::parse(input);
    let max = cons.iter().max_by_key(|c| c.id).unwrap().id;
    let mut connections = vec![HashSet::new(); max + 1];
    // fill missing connections
    for connection in cons.into_iter() {
        for c in connection.con {
            connections[connection.id].insert(c);
            connections[c].insert(connection.id);
        }
    }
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
        while let Some((id, dist)) = queue.pop_front() {
            let next = &connections[id];
            for n in next {
                if !distance.contains_key(n) {
                    distance.insert(*n, dist + 1);
                    queue.push_back((*n, dist + 1));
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
    #[test]
    fn test_part1() {
        let input = "7-8
6-9,8
1-4,6
5-7,6,2
9-2,4
3-1
8-3";
        assert_eq!(part1(input), 6);
    }
}
