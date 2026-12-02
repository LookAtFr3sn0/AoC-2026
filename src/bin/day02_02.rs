use std::fs::File;
use std::path::Path;
use std::io::prelude::*;

fn order(letter: &char) -> u8 {
    match letter {
        'r' => 1,
        'o' => 6,
        'y' => 5,
        'g' => 4,
        'b' => 3,
        _ => 2,
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/input02-01.txt");
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut commands: Vec<char> = contents.chars().collect();

    commands.sort_by_key(|a| order(a));

    let waypoints = "roygbv".repeat(1000);
    let mut index: usize = 0;
    let mut current: usize = 0;

    while index < commands.len() {
        current += 1;
        while waypoints.as_bytes()[current] as char != commands[index] {
            current += 1;
        }
        index += 1;
    }
    println!("{}", current);
    Ok(())
}