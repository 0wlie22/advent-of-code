use std::collections::HashMap;
use indexmap::IndexMap;

fn main() {
    let file_name = "inputs/day-2.txt";
    let pattern_size = 6;
    let mut distance = 0;

    let map: IndexMap<String, i32> = IndexMap::from([
        ("r".to_string(), 1),
        ("o".to_string(), 2),
        ("y".to_string(), 3),
        ("g".to_string(), 4),
        ("b".to_string(), 5),
        ("v".to_string(), 6),
    ]);

    let mut data_sorted: HashMap<String, i32> = HashMap::new();

    let data: String = std::fs::read_to_string(file_name).expect("Unable to read file");
    let mut previous_index = 1;
    let mut current_index;

    // Part 1
    for (_, c) in data.chars().enumerate() {
        current_index = *map.get(&c.to_string()).unwrap_or(&0);
        if current_index > previous_index {
            distance += current_index - previous_index
        } else {
            distance += (pattern_size - previous_index) + current_index;
        }
        previous_index = current_index;
    }
    println!("Distance: {}", distance);


    // Part 2
    for (_, c) in data.chars().enumerate() {
        if c == '\n' {
            continue;
        }
        if let Some(count) = data_sorted.get_mut(&c.to_string()) {
            *count += 1;
        } else {
            data_sorted.insert(c.to_string(), 1);
        }
    }

    let mut difference = 0;
    let mut previous_index: i32 = 1;
    let distance_sorted: i32 = map
        .iter()
        .map(|(index, value)| {
            if *value != previous_index {
                difference += value - previous_index;
                previous_index = *value;
            }
            let value = 6 * data_sorted.get(index).unwrap_or(&0);
            value
        })
        .sum();
    println!("Distance sorted: {}", distance_sorted - difference);



}
