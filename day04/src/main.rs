use std::{collections::VecDeque, fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let p = part2("input.txt")?;
    println!("{p}");
    // let p2 = part2("input.txt")?;
    // assert_eq!(p1, 16);
    // / assert_eq!(p2, 136550880);
    Ok(())
}

fn part2(filename: &str) -> std::io::Result<usize> {
    let contents  = read_file(filename)?;
    let contents: Vec<char> = contents.into_iter().flatten().collect();
    let lngth = get_smallest_inst_p2(contents);
    println!("{:?}", lngth);
    Ok(1)
}


fn part1(filename: &str) -> std::io::Result<usize>  {
    let contents = read_file(filename)?;
    let mut count = 0;
    for (i, row) in contents.iter().enumerate() {
        println!("({i}/{})", contents.len());
        count += get_smallest_inst(row.clone());
    }
    println!("{:?}", contents);
    Ok(count)
}

fn get_smallest_inst_p2(row: Vec<char>) -> usize {
    let mut vec: VecDeque<Vec<char>> = "roygbv"
        .chars()
        .enumerate()
        .map(|(idx, chr)| get_with_char(&row, chr, idx))
        .collect();

    while !vec.is_empty() {
        let row = vec.pop_front().unwrap();

        // let str: String = row.iter().collect();

        let i = row.iter().position(|chr| *chr == '?');
        if let Some(i) = i {
            // println!("For {:?} - ({i})", str);
            for chr in "roygbv".chars() {
                let x = get_with_char(&row, chr, i);
                let lngth = truncated_length_p2(&x);
                if lngth != -1 {
                    return lngth.try_into().unwrap();
                }
                vec.push_back(x);
            }
        }
    }
    row.len()
}

fn get_with_char(row: &Vec<char>, chr: char, idx: usize) -> Vec<char> {
    let mut x = row.clone();
    x[idx] = chr;
    x
}

fn get_smallest_inst(row: Vec<char>) -> usize {
    for (i, chr) in row.iter().enumerate() {
        if *chr == '?' {
            let mut min = row.len();
            for clr in "roygbv".chars() {
                let mut x = row.clone();
                x[i] = clr;
                let new_min = get_smallest_inst(x);
                if new_min < min {
                    min = new_min;
                }
            }
            return min;
        }
    }
    truncated_length(row)
}

fn truncated_length_p2(row: &Vec<char>) -> i32 {
    let idx = row.iter().position(|c| *c == '?');
    match idx {
        Some(i) => {
        let rpeat =  row.len().div_ceil(i);
        let section  = &row[0..i].repeat(rpeat);

        let check = section.iter().take(row.len());

        for (idx, chr) in check.into_iter().enumerate() {
            if row[idx] != *chr && row[idx] != '?' {
                return -1;
            }
        }

        i.try_into().unwrap()
        }
        None => row.len().try_into().unwrap()
    }
}

fn truncated_length(row: Vec<char>) -> usize {
    for i in 1..row.len() {
        let rpeat =  row.len().div_ceil(i);
        let section  = &row[0..i].repeat(rpeat);

        let check = section.iter().take(row.len());
        if row.iter().eq(check) {
            return i;
        }
    }
    return row.len();
}


fn read_file(filename: &str) -> std::io::Result<Vec<Vec<char>>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut vec: Vec<Vec<char>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let row: Vec<char> = line.chars().collect();
        vec.push(row);
    }
    // println!("{:?}", vec);
    Ok(vec)
}
