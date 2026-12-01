use std::{cmp::Reverse, collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    part2()
}

fn part2() -> std::io::Result<()> {
    let file = File::open("input.txt")?;
    let reader = BufReader::new(file);

    let mut map: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line?.parse().unwrap_or_default();

        if num == 0 {
            continue;
        }

        if map.contains_key(&num) {
            let test = map.get(&num).unwrap();
            map.insert(num, test + 1);
        } else {
            map.insert(num, 1);
        }
    }

    let mut x: Vec<(i32, i32)> = map.into_iter().collect();
    x.sort_by_key(|k| k.1);

    let r: i32 = x.iter().take(3).map(|a| a.0).fold(1, |acc, x| acc * x);
    println!("{:?}", r);


    Ok(())
}

fn part1() -> std::io::Result<()>  {
    let file = File::open("test.txt")?;
    let reader = BufReader::new(file);

    let mut map: HashMap<i32, i32> = HashMap::new();

    for line in reader.lines() {
        let num: i32 = line?.parse().unwrap_or_default();

        if map.contains_key(&num) {
            let test = map.get(&num).unwrap();
            map.insert(num, test + 1);
        } else {
            map.insert(num, 1);
        }
    }

    let mut x: Vec<(i32, i32)> = map.into_iter().collect();
    x.sort_by_key(|k| Reverse(k.1));

    let r: i32 = x.iter().take(3).map(|a| a.0).fold(1, |acc, x| acc * x);
    println!("{:?}", r);


    Ok(())
}
