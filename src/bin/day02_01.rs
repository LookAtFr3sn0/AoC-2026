use std::fs::File;
use std::path::Path;
use std::io::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {

    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/input02-01.txt");
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let commands = contents.as_bytes();
    let waypoints = "roygbv".repeat(1000);
    let mut index: usize = 0;
    let mut current: usize = 0;

    while index < commands.len() {
        while waypoints.as_bytes()[current] != commands[index] {
            current += 1;
        }
        current += 1;
        index += 1;
    }
    println!("{}", current - 1);
    Ok(())
}