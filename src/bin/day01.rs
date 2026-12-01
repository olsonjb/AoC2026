use std::{collections::HashMap, fs};

fn main() {
    let input = fs::read_to_string("inputs/day01.txt").expect("Error reading input");
    let mut count_map = HashMap::new();

    for line in input.lines() {
        // .entry represents entry regardless of whether key exists
        // * makes it so we're operating on the value rather than the ref
        *count_map.entry(line).or_insert(0) += 1;
    }

    // mut so we can sort in place afterward
    // collect runs the iterator and stores each item into a collection, determined by type
    let mut entries: Vec<(&&str, &i32)> = count_map.iter().collect();
    // bars "|" are for closure around params
    // a and b are like py tuples, so a.1 is like a[1]
    entries.sort_by(|a, b| b.1.cmp(a.1));

    println!("# Part 1");
    let mut product = 1;
    for (key, count) in entries.iter().take(3) {
        println!("{key}: {count}");
        product *= key.parse::<i32>().expect("Key is not a number");
    }
    println!("Product: {product}");

    entries.sort_by(|a, b| a.1.cmp(b.1));
    let mut product_pt2 = 1;

    println!("# Part 2");
    for (key, count) in entries.iter().take(3) {
        println!("{key}: {count}");
        product_pt2 *= key.parse::<i32>().expect("Key is not a number");
    }
    println!("Product: {product_pt2}");
}
