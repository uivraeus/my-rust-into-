use std::error::Error;

fn double_number(input: &str) -> Result<i32, Box<dyn Error>> {
    let number: i32 = input.parse()?;
    Ok(number * 2)
}

fn first_word(text: &str) -> Option<&str> {
    let word = text.split_whitespace().next()?;
    Some(word)
}

fn main() {
    for input in ["21", "oops"] {
        match double_number(input) {
            Ok(value) => println!("{input}: {value}"),
            Err(error) => eprintln!("{input}: {error}"),
        }
    }

    for text in ["hello Rust", "   "] {
        match first_word(text) {
            Some(word) => println!("first word: {word}"),
            None => println!("no first word"),
        }
    }
}
