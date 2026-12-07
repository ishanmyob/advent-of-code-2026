use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::fs::File;

fn main() -> std::io::Result<()> {
    let p = part1("input.txt")?;
    println!("{p}");


    // let test = vec!["9".to_string(), "/2".to_string(), "/2".to_string()];
    // println!("test - {:?}", convert_many(&test));
    // let p2 = part2("input.txt")?;
    // assert_eq!(p1, 16);
    // / assert_eq!(p2, 136550880);
    Ok(())
}

#[derive(Debug, Clone)]
struct Node {
    val: String,
    connected_vals: HashSet<String>
}

fn part1(filename: &str) -> std::io::Result<String> {
    let x = read_file(filename)?;
    let mut nodes = make_graph(x);

    let mut outer = get_outer(&nodes);
    while nodes.len() > 1 {
        // println!("{:?}", nodes);
        let node = outer.pop();
        match node {
            Some(n) =>  {
                let str = n.val.clone();
                // println!("purging {}", str);
                nodes = purge_nodes(&nodes, &str);
                let position = nodes.iter().position(|n| n.val == str).unwrap();
                nodes.remove(position);
            },
            None => {
                if nodes.len() == 1 {
                    panic!("idkdkk");
                }
                outer = get_outer(&nodes);
            }
        };
    }

    // println!("{:?}", nodes);
    Ok(nodes[0].val.clone())
}

fn get_outer(nodes: &Vec<Node>) -> Vec<Node> {
    nodes.iter().filter(|f| f.connected_vals.len() < 4).cloned().collect::<Vec<_>>()
}

fn purge_nodes(nodes: &Vec<Node>, val: &String) -> Vec<Node> {
    let mut nodes = nodes.clone();
    let idx = nodes.iter().position(|f| f.val == *val);
    match idx {
        Some(idx) => {
            for connected_val in nodes[idx].connected_vals.clone() {
                let node = nodes.iter_mut().find(|f| f.val == connected_val).unwrap();
                node.connected_vals.remove(val);
                // println!("removing for - {}", node.val)
            }
            nodes[idx].connected_vals = HashSet::new();
            nodes
        },
        None => nodes
    }
}

fn make_graph(lines: Vec<Vec<String>>) -> Vec<Node> {
    let mut nodes: Vec<Node> = Vec::new();
    for i in lines.iter() {
        let main = i.first().unwrap();
        let node = nodes.iter_mut().find(|f| f.val == *main);
        match node {
            Some(n) => {
                for idx in 1..i.len() {
                    n.connected_vals.insert(i[idx].clone());
                }
            },
            None => {
                let mut connected = HashSet::new();
                for idx in 1..i.len() {
                    connected.insert(i[idx].clone());
                }
                let nd = Node { val: main.clone(), connected_vals:connected };
                nodes.push(nd);
            }
        };
        for idx in 1..i.len() {
            let node = nodes.iter_mut().find(|f| f.val == i[idx]);
            match node {
                Some(n) => {
                    n.connected_vals.insert(main.clone());
                },
                None => {
                    let mut connected = HashSet::new();
                    connected.insert(main.clone());
                    let nd = Node { val: i[idx].clone(), connected_vals:connected };
                    nodes.push(nd);
                }
            }
        }

    }
    nodes
}

fn part2(_filename: &str) -> std::io::Result<String>  {
    Ok("a".to_string())
}

fn read_file(filename: &str) -> std::io::Result<Vec<Vec<String>>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut vec: Vec<Vec<String>> = Vec::new();

    for line in reader.lines() {
        let line = line?;
        let row: Vec<String> = line.split(&['-', ','][..])
            .filter(|s| !s.trim().is_empty())
            .map(|f| String::from(f))
            .collect();
        vec.push(row);
    }
    Ok(vec)
}
