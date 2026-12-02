use std::{collections::HashMap, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let p1 = part2("input.txt")?;
    println!("{p1}");
    // let p2 = part2("input.txt")?;
    // assert_eq!(p1, 16);
    // / assert_eq!(p2, 136550880);
    Ok(())
}

fn part2(filename: &str) -> std::io::Result<usize> {
    let mut chars = read_input(filename)?; 
// println!("{:?}", chars);

    let weight = HashMap::from([
    ('r', 6),
    ('o', 1),
    ('y', 2),
    ('g', 3),
    ('b', 4),
    ('v', 5),
]);

chars.sort_by(|a, b| weight.get(b).unwrap().cmp(weight.get(a).unwrap()));

// println!("{:?}", chars);
let distance = calc_distance(chars);
    Ok(distance)

}

fn _part1(filename: &str) -> std::io::Result<usize>  {
    let chars = read_input(filename)?; 
    let distance = calc_distance(chars);
    // roygbv
    // 0 - r 
    // 1 - o 
    // 2 - y 
    // 3 - g 
    // 4 - b 
    // 5 - v 


    Ok(distance)
    // let mut x: Vec<(i32, i32)> = map.into_iter().collect();
    // x.sort_by_key(|k| Reverse(k.1));
    //
    // let r: i32 = x.iter().take(3).map(|a| a.0).product();
    //
    // Ok(r)
}

fn calc_distance(chars: Vec<char>) -> usize { 
let waypoints = vec!['r', 'o', 'y', 'g', 'b', 'v'];
    let mut distance = 0;
    for chr in chars.iter() {
        let mut curr_pos = distance % waypoints.len();
        // println!("I am at {}, looking for {chr}", waypoints[curr_pos]);
        for _waypoint in waypoints.iter() {
            curr_pos = (curr_pos + 1) % waypoints.len();
            distance += 1;
            if waypoints[curr_pos] == *chr {
                break;
            }
        }
    }
    distance
}

fn read_input(filename: &str) -> std::io::Result<Vec<char>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    for line in reader.lines() {
        let line = line?;
        if line.is_empty() {
            continue;
        }
        let chars: Vec<char>  = line.chars().collect();
        return Ok(chars);
    }

    Ok(vec![])
}
