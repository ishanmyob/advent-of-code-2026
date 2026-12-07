use std::io::{BufRead, BufReader};
use std::fs::File;
use std::ops::Div;

use crate::Op::AT;

#[derive(Debug, PartialEq)]
enum Op {
    AT,
    BETWEEN,
    FROM
}

#[derive(Debug)]
struct Position {
    x: i32,
    y: i32
}

#[derive(Debug)]
struct Location {
    id: String,
    op: Op,
    params: Vec<String>,
    position: Option<Position>
}

fn main() -> std::io::Result<()> {
    let p = part2("input.txt")?;
    println!("{p}");


    Ok(())
}

fn find_key<'a>(locations: &'a Vec<Location>, id: &'a String) ->  Option<&'a Location> {
    for loc in locations {
        if loc.id == *id {
            return Some(loc);
        }
    }
    None
}

fn part1(filename: &str) -> std::io::Result<String> {
    let val = read_file(filename)?;

    let mut locations = Vec::new();

    for row in val {
        locations.push(convert_to_location(row));
    }

    loop {
        let showel = &"SHOVEL".to_string();
        let loc = find_key(&locations, showel).unwrap();
        if loc.op == Op::AT {
            return Ok(format!("{},{}", loc.position.as_ref().unwrap().x, loc.position.as_ref().unwrap().y));
        }
        locations = normalize_locations(locations);
    }
}

fn normalize_locations(mut locations: Vec<Location>) -> Vec<Location> {
    for idx in 0..locations.len() {
        let loc = &locations[idx];
        match loc.op {
            Op::AT => {},
            Op::BETWEEN => {
                let Some(from_loc) = find_key(&locations, &loc.params[0]) else {
                    continue;
                };
                let Some(to_loc) = find_key(&locations, &loc.params[1]) else {
                    continue;
                };
                match (&from_loc.position, &to_loc.position) {
                    (Some(f), Some(t)) => {
                        let p = Position {
                            x: (f.x + t.x).div(2),
                            y: (f.y + t.y).div(2)
                        };
                        locations[idx].position = Some(p);
                        locations[idx].op = AT;
                    },
                    (_, _) => {}
                }
            },
            Op::FROM => {
                // { id: "B", op: FROM, params: ["+17,-161", "A"], position: None },
                let Some(from_id) = loc.params.last() else {
                    continue;
                };
                let Some(from_loc) = find_key(&locations, from_id) else {
                    continue;
                };
                match &from_loc.position {
                    Some(f) => {
                        let coords = loc.params.first().unwrap().split(",").collect::<Vec<_>>();
                        let pos_x: i32 = coords.first().unwrap().trim_start_matches("+").parse().unwrap();
                        let pos_y: i32 = coords.last().unwrap().trim_start_matches("+").parse().unwrap();
                        let p = Position {
                            x: f.x + pos_x,
                            y: f.y + pos_y
                        };
                        locations[idx].position = Some(p);
                        locations[idx].op = AT;
                    },
                    None => {}
                }
            },
        }
    }
    locations
}

fn part2(filename: &str) -> std::io::Result<String> {
    let val = read_file(filename)?;

    let mut locations = Vec::new();

    for row in val {
        locations.push(convert_to_location(row));
    }

    loop {
        let showel = &"GPFN".to_string();
        let loc = find_key(&locations, showel).unwrap();
        if loc.op == Op::AT {
            return Ok(format!("{},{}", loc.position.as_ref().unwrap().x, loc.position.as_ref().unwrap().y));
        }
        locations = normalize_locations(locations);
        println!("------------------{:?}---------------\n\n\n", locations);
    }
}

fn convert_to_location(row: String) -> Location {
    let n = row.split("is ")
        .filter(|s| !s.trim().is_empty())
        .collect::<Vec<_>>();

    let id = n.first().unwrap().trim().to_string();

    if n[1].starts_with("at") {
        // E is at 10379,13888
        let r = n[1].split(",").collect::<Vec<_>>();
        let x:i32 = r[r.len() - 2].trim_start_matches("at ").parse().unwrap();
        let y:i32 = r[r.len() - 1].parse().unwrap();

        Location {
            id: id,
            op: Op::AT,
            params: vec![],
            position: Some(Position { x:x, y:y})
        }
    } else if n[1].starts_with("+") || n[1].starts_with("-") {
        // C is -91,+60 from D
        let entities = n[1].split(" ").collect::<Vec<_>>();
        let coords = entities.first().unwrap().to_string();
        let assoc = entities.last().unwrap().to_string();
        let params = vec![coords, assoc];
        Location {
            id: id,
            op: Op::FROM,
            params: params,
            position: None
        }

    } else if n[1].starts_with("between") {
        // D is between E and B
        let entities = n[1].split(" ").collect::<Vec<_>>();
        let from = entities[entities.len() - 3].to_string();
        let to = entities[entities.len() - 1].to_string();
        let params = vec![from, to];
        Location {
            id: id,
            op: Op::BETWEEN,
            params: params,
            position: None
        }
    } else {
        println!("{:?}", n[1]);
        panic!("shouldnt be herE");
    }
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
