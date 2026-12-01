use std::{cmp::Reverse, collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let p1 = part1("input.txt")?;
    let p2 = part2("input.txt")?;
    assert_eq!(p1, 609261609);
    assert_eq!(p2, 136550880);
    Ok(())
}

fn part2(filename: &str) -> std::io::Result<i32> {
    let map = read_counts(filename)?;

    let mut x: Vec<(i32, i32)> = map.into_iter().collect();
    x.sort_by_key(|k| k.1);

    let r: i32 = x.iter().take(3).map(|a| a.0).product();

    Ok(r)
}

fn part1(filename: &str) -> std::io::Result<i32>  {
    let map = read_counts(filename)?;

    let mut x: Vec<(i32, i32)> = map.into_iter().collect();
    x.sort_by_key(|k| Reverse(k.1));

    let r: i32 = x.iter().take(3).map(|a| a.0).product();

    Ok(r)
}

fn read_counts(filename: &str) -> std::io::Result<HashMap<i32, i32>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut map = HashMap::new();

    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let num: i32 = line.parse().unwrap();

        *map.entry(num).or_insert(0) += 1;
    }
    Ok(map)
}
