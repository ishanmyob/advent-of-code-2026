use std::{fs::File, io::{BufRead, BufReader}};

fn main() -> std::io::Result<()> {
    let p = part2("input.txt")?;
    println!("{p}");
    // let p2 = part2("input.txt")?;
    // assert_eq!(p1, 16);
    // / assert_eq!(p2, 136550880);
    Ok(())
}

#[allow(dead_code)]
fn is_out_of_range(x: i32, y: i32, len: i32) -> bool {
    x < 0 || y < 0 || x >= len || y >= len
}


fn part2(filename: &str) -> std::io::Result<usize> {
    let grid = read_file(filename)?;

    let mut count = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, chr) in row.iter().enumerate() {
            if *chr == '.' {
                continue;
            }
            for ix in 1..(row.len() - i) {
                for jx in 0..(row.len() - j) {
                    if try_range(ix, jx, i, j, row, &grid) {
                        count+=1;
                    }
                }
            }
        }
    }
    Ok(count)
}

fn try_range(ix: usize, jx: usize, i: usize, j: usize, row: &Vec<char>, grid: &Vec<Vec<char>>) -> bool {
    let jx: i32 =  jx.try_into().unwrap();
    let ix: i32 =  ix.try_into().unwrap();
    let i: i32 =  i.try_into().unwrap();
    let j: i32 =  j.try_into().unwrap();

    let len: i32 = row.len().try_into().unwrap();

    let ax= i + ix;
    let ay= j + jx;

    if is_out_of_range(ax, ay, len) {
        return false;
    }

    let bx= ax - jx;
    let by= ay + ix;

    if is_out_of_range(bx, by, len) {
        return false;
    }


    let cx: i32 = bx - ix;
    let cy: i32 = by - jx;

    if is_out_of_range(cx, cy, len) {
        return false;
    }

    let ax:usize = ax.try_into().unwrap();
    let ay:usize = ay.try_into().unwrap();
    let bx:usize = bx.try_into().unwrap();
    let by:usize = by.try_into().unwrap();
    let cx:usize = cx.try_into().unwrap();
    let cy:usize = cy.try_into().unwrap();

    // println!("trying osmethign - {ax},{ay}...{bx}{by}....{cx}{cy}");
    if grid[ax][ay] == '#' && grid[bx][by] == '#' && grid[cx][cy] == '#' {
        return true;
    }

    false
}

fn _part1(filename: &str) -> std::io::Result<usize>  {
    let grid = read_file(filename)?;

    let mut count = 0;
    for (i, row) in grid.iter().enumerate() {
        for (j, chr) in row.iter().enumerate() {
            if *chr == '.' {
                continue;
            }
            // println!("at {i},{j}");
            for ix in 1..(row.len() - i) {
                if j + ix >= row.len() {
                    continue;
                }
                // println!("checking {ix} range");
                if grid[i+ix][j+ix] == '#' && grid[i][j+ix] == '#' && grid[i+ix][j] == '#' {
                    // println!("yes!");
                    count+=1;
                }

            }
        }
    }
    Ok(count)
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
