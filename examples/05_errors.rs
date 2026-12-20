use std::num::ParseIntError;

fn double_number(input: &str) -> Result<i32, ParseIntError> {
    let number: i32 = input.parse()?;
    Ok(number * 2)
}

fn main() {
    for input in ["21", "oops"] {
        match double_number(input) {
            Ok(value) => println!("{input}: {value}"),
            Err(error) => eprintln!("{input}: {error}"),
        }
    }
}
