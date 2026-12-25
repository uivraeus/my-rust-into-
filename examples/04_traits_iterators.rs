use std::fmt::Display;

fn show<T: Display>(value: T) {
    println!("{value}");
}

fn main() {
    let values = [1, 2, 3, 4, 5];
    let doubled_even: Vec<i32> = values
        .iter()
        .copied()
        .filter(|value| *value % 2 == 0)
        .map(|value| value * 2)
        .collect();
    show(format!("even values doubled: {doubled_even:?}"));
    println!("original is still available: {values:?}");
}
