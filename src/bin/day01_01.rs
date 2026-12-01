use std::collections::HashMap;
use std::fs::File;
use std::path::Path;
use std::io::prelude::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("inputs/input01-01.txt");
    let mut file = File::open(path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;

    let mut nums: Vec<&str> = contents.lines().collect();
    let mut frequency: HashMap<&str, usize> = HashMap::new();
    
    for n in &nums {
        *frequency.entry(n).or_insert(0) += 1;
    }

    nums.sort_by(|a, b| frequency.get(b).unwrap().cmp(frequency.get(a).unwrap()));
    nums.dedup();

    let n1: i64 = nums[0].parse()?;
    let n2: i64 = nums[1].parse()?;
    let n3: i64 = nums[2].parse()?;
    println!("{} {} {}", n1, n2, n3);

    let result = n1 * n2 * n3;
    println!("{}", result);

    Ok(())
}