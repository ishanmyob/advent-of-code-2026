use std::collections::{HashSet, VecDeque};
use std::io::{BufRead, BufReader};
use std::fs::File;

fn main() -> std::io::Result<()> {
    let p = part2("input.txt")?;
    println!("{p}");


    // let test = vec!["9".to_string(), "/2".to_string(), "/2".to_string()];
    // println!("test - {:?}", convert_many(&test));
    // let p2 = part2("input.txt")?;
    // assert_eq!(p1, 16);
    // / assert_eq!(p2, 136550880);
    Ok(())
}

fn part2(filename: &str) -> std::io::Result<usize> {
    let contents = read_file(filename)?;
    let contents = contents.first().unwrap();
    println!("{:?}", contents);

    let mut nums = HashSet::new();
    let mut vec = VecDeque::new();

    for op in contents {
        vec.push_back(vec![String::from(op)]);
    }

    while !vec.is_empty() {
        let ops = vec.pop_back().unwrap();
        let nm = convert_many(&ops);
        if nm.len() > 4 {
            continue;
        }
        if nums.contains(&nm) {
            continue;
        }
        nums.insert(nm);
        for op in contents {
            let mut ops = ops.clone();
            ops.push(op.clone());
            vec.push_back(ops);
        }
    }
    // println!("{:?}", nums);
    let total: usize = nums.iter().map(|f| f.parse::<usize>().unwrap()).sum();
    Ok(total)
}

fn part1(filename: &str) -> std::io::Result<usize>  {
    let contents = read_file(filename)?;
    let contents = contents.first().unwrap();
    println!("{:?}", contents);

    let mut nums = HashSet::new();
    let mut vec = VecDeque::new();

    for op in contents {
        vec.push_back(vec![String::from(op)]);
    }

    while !vec.is_empty() {
        let ops = vec.pop_back().unwrap();
        let nm = convert_many(&ops);
        nums.insert(nm);
        if ops.len() != 3 {
            for op in contents {
                let mut ops = ops.clone();
                ops.push(op.clone());
                vec.push_back(ops);
            }
        }
    }
    println!("{:?}", nums);
    let total: usize = nums.iter().map(|f| f.parse::<usize>().unwrap()).sum();
    Ok(total)
}

fn convert_many(ops: &Vec<String>) -> String {
    let mut num = String::from("0");
    for i in ops {
        num = convert(i, &num);
    }
    num
}

#[allow(unstable_features)]
fn convert(op: &str, num: &str) -> String {
    if op.contains("->") {
        let from = op.chars().next().unwrap();
        let to = op.chars().last().unwrap();
        String::from(num).chars().map(|f| if f == from { to } else { f }).collect()
    } else if op.starts_with("*") {
        let dec: usize = op.split("*").last().unwrap().parse().unwrap();
        let amt: usize = num.parse().unwrap();
        (dec * amt).to_string()
    } else if op.starts_with("/") {
        let dec: usize = op.split("/").last().unwrap().parse().unwrap();
        let amt: usize = num.parse().unwrap();
        if amt == 0 {
            "0".to_string()
        } else {
            (amt / dec).to_string()
        }
    } else if op == "bksp" {
        if num.len() == 1 {
            return "0".to_string();
        }
        let mut amt = String::from(num);
        match amt.pop() {
            Some(_) => amt,
            None => String::from("0")
        }

    } else if op == "oct" {
        let amt: usize = num.parse().unwrap();
        format!("{amt:o}")
    } else {
        let mut amt = String::from(num);
        amt.push_str(op);
        let num:usize = amt.parse().unwrap();
        num.to_string()
    }
}


fn read_file(filename: &str) -> std::io::Result<Vec<Vec<String>>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut vec: Vec<Vec<String>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let row: Vec<String> = line.split(&['[', ']'][..])
            .filter(|s| !s.trim().is_empty())
            .map(|f| String::from(f))
            .collect();
        vec.push(row);
    }
    Ok(vec)
}
