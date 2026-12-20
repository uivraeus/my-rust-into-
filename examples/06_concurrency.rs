use std::thread;

fn main() -> thread::Result<()> {
    let values: Vec<_> = (1..=4).collect();
    let worker = thread::spawn(move || values.iter().sum::<i32>());
    let sum = worker.join()?;
    println!("sum from worker: {sum}");
    Ok(())
}
