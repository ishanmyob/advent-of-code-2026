use std::io::{BufRead, BufReader};
use std::fs::File;


fn main() -> std::io::Result<()> {
    let p = part1("input.txt")?;
    println!("{p}");


    Ok(())
}

fn part1(filename: &str) -> std::io::Result<String> {
    let inpt = read_file(filename)?;
    let seed = inpt[0].split(": ").last().unwrap();
    let start: usize = inpt[1].split(": ").last().unwrap().parse().unwrap();
    let end: usize = inpt[2].split(": ").last().unwrap().parse().unwrap();


    let mut base = String::from(seed);

    let total_length = start + end;
    let mut i = 0;
    while base.len() < total_length {
        //0..0
        //1..2
        //2..4
        //3..6
        //4..8
        let slice: String = base[i..=i+i].to_owned().chars().rev().collect();
        base.push_str(&slice);
        println!("{i}/{}", total_length);
        i+=1;
    }
    println!("{:?}", base);
    println!("start - {start}, {end}");
    let password = &base[start-1..start-1+end];
    println!("password - {:?}", password);

    Ok(password.to_string())
}

fn part2(filename: &str) -> std::io::Result<String> {
    Ok("1".to_string())
}

fn read_file(filename: &str) -> std::io::Result<Vec<String>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut vec: Vec<String> = Vec::new();

    for line in reader.lines() {
        let row = line?;
        vec.push(row);
    }
    Ok(vec)
}
