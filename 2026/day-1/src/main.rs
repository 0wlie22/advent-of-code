use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufRead};
use std::path::Path;

fn main() -> io::Result<()> {
    let file_name = "inputs/day-1.txt";
    let mut map: HashMap<String, i32> = HashMap::new();
    let mut product_biggest = 1;
    let mut product_smallest = 1;

    if let Ok(lines) = read_lines(file_name) {
        for line in lines.map_while(Result::ok) {
            if map.contains_key(&line) {
                let count = map.get_mut(&line).unwrap();
                *count += 1;
            } else {
                map.insert(line.to_string(), 1);
            }
        }
    }

    let mut count = 3;
    loop {
        if count == 0 {
            break;
        }

        // Part 1
        let biggest = map
            .iter()
            .max_by_key(|entry| entry.1)
            .map(|(key, value)| (key.clone(), *value))
            .unwrap_or(("".to_string(), 0));
        println!("The big number is: {} with count {}", biggest.0, biggest.1);
        map.remove(&biggest.0);
        product_biggest *= biggest.0.parse::<i32>().unwrap();

        // Part 2
        let smallest = map
            .iter()
            .min_by_key(|entry| entry.1)
            .map(|(key, value)| (key.clone(), *value))
            .unwrap_or(("".to_string(), 0));
        println!(
            "The small number is: {} with count {}",
            smallest.0, smallest.1
        );
        map.remove(&smallest.0);
        count -= 1;
        product_smallest *= smallest.0.parse::<i32>().unwrap();
    }

    println!("The product of three biggest numbers is: {}", product_biggest);
    println!("The product of three smallest numbers is: {}", product_smallest);

    Ok(())
}

fn read_lines<P>(file_name: P) -> io::Result<io::Lines<io::BufReader<File>>>
where
    P: AsRef<Path>,
{
    let file = File::open(file_name)?;
    Ok(io::BufReader::new(file).lines())
}
