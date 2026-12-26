fn main() {
    let language = "Rust";
    let mut count = 2;
    count += 1;
    let description = if count > 2 { "several" } else { "a few" };
    println!("{description} {language} examples: {count}");

    let count = "three"; // Shadowing the previous count variable
    println!("Count as a string: {count}");

    let numbers = [1, 2, 3];
    for number in numbers {
        println!(
            "{number} squared is {} and cube is {}",
            square(number),
            cube(number)
        );
    }
}

fn square(value: i32) -> i32 {
    value * value
}

fn cube(value: i32) -> i32 {
    value * value * value
}
