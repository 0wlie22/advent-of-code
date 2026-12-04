use std::cmp;

fn main() {
    let file_name = "inputs/day-3.txt";
    let tree_char = '#';

    let data_string: String = std::fs::read_to_string(file_name)
        .expect("Unable to read file")
        .strip_suffix("\n")
        .unwrap()
        .to_string();

    let data_split = data_string.split("\n").collect::<Vec<&str>>();
    let mut data = Vec::new();
    for i in 0..data_split.len() {
        let mut row = Vec::new();
        for j in 0..data_split[i].len() {
            row.push(data_split[i].chars().nth(j).unwrap());
        }
        data.push(row);
    }

    let mut tree_count = 0;

    // Part 1
    for i in 0..data.len() - 1 {
        for j in 0..data[i].len() - 1 {
            if data[i][j] == tree_char {
                let limit = cmp::min(data[i].len() - j, data.len() - i);
                for k in 1..limit {
                    if data[i][j + k] == tree_char
                        && data[i + k][j] == tree_char
                        && data[i + k][j + k] == tree_char
                    {
                        tree_count += 1;
                    }
                }
            }
        }
    }

    println!("Tree count: {}", tree_count);

    // Part 2
    let mut rotated_tree_count = 0;
    let mut coord_0: (i32, i32);
    let mut coord_1: (i32, i32);
    let mut coord_2: (i32, i32);
    let mut coord_3: (i32, i32);

    for i in 0..data.len() {
        for j in 0..data[i].len() {
            if data[i][j] == tree_char {
                for k in 1..data.len() {
                    for r in 1..k + 1 {
                        coord_0 = (i as i32, j as i32);
                        coord_1 = (i as i32 + r as i32, j as i32 + k as i32 - r as i32);
                        coord_2 = (i as i32 + k as i32 - r as i32, j as i32 - r as i32);
                        coord_3 = (i as i32 + k as i32, j as i32 + k as i32 - 2 * r as i32);
                        if (coord_1.0 >= data.len() as i32 || coord_1.0 < 0)
                            || (coord_1.1 >= data[0].len() as i32 || coord_1.1 < 0)
                            || (coord_2.0 >= data.len() as i32 || coord_2.0 < 0)
                            || (coord_2.1 >= data[0].len() as i32 || coord_2.1 < 0)
                            || (coord_3.0 >= data.len() as i32 || coord_3.0 < 0)
                            || (coord_3.1 >= data[0].len() as i32 || coord_3.1 < 0)
                            || (coord_0.0 >= data.len() as i32 || coord_0.0 < 0)
                            || (coord_0.1 >= data[0].len() as i32 || coord_0.1 < 0)
                        {
                            continue;
                        }
                        if data[coord_1.0 as usize][coord_1.1 as usize] == tree_char
                            && data[coord_2.0 as usize][coord_2.1 as usize] == tree_char
                            && data[coord_3.0 as usize][coord_3.1 as usize] == tree_char
                        {
                            rotated_tree_count += 1;
                        }
                    }
                }
            }
        }
    }

    println!("Rotated tree count: {}", rotated_tree_count);
}
