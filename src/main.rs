use std::{env, error::Error, fs, io};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = env::args_os().skip(1);
    let path = args.next().ok_or_else(|| {
        io::Error::new(io::ErrorKind::InvalidInput, "usage: word-lab <text-file>")
    })?;
    if args.next().is_some() {
        return Err(
            io::Error::new(io::ErrorKind::InvalidInput, "usage: word-lab <text-file>").into(),
        );
    }

    let text = fs::read_to_string(path)?;
    let report = word_lab::analyze(&text);
    println!("{}", serde_json::to_string_pretty(&report)?);
    Ok(())
}
