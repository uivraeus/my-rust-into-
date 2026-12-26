use std::{
    sync::{Arc, Mutex, mpsc},
    thread,
};

fn main() {
    thread_example();
    channel_example();
    mutex_example();
}

fn thread_example() {
    let values: Vec<_> = (1..=4).collect();
    let worker = thread::spawn(move || (values.iter().sum::<i32>(), values.iter().len()));
    // this won't work:
    // for value in &values {
    //     println!("value after moved: {value}");
    // }
    let (sum, len) = worker.join().expect("sum worker panicked");
    println!("sum from worker: {sum}, length: {len}");
}

fn channel_example() {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        let message1 = String::from("hello from worker");
        sender.send(message1).expect("receiver disconnected");
        //this worn't work:
        //print!("same String after already sent: {message1}\n");
        let message2 = String::from("hello again from worker");
        sender.send(message2).expect("receiver disconnected");
    });

    let message1 = receiver.recv().expect("sender disconnected");
    let message2 = receiver.recv().expect("sender disconnected");
    worker.join().expect("message worker panicked");
    println!("received: {message1}");
    println!("received: {message2}");
}

fn mutex_example() {
    let counter = Arc::new(Mutex::new(0));
    let mut workers = Vec::new();

    for _ in 0..4 {
        let counter = Arc::clone(&counter);
        workers.push(thread::spawn(move || {
            for _ in 0..2_000 {
                let mut count = counter.lock().expect("counter mutex poisoned");
                *count += 1;
            }
        }));
    }

    // without joining the workers, the final count may not be accurate (/complete)
    for worker in workers {
        worker.join().expect("counter worker panicked");
    }
    let count = counter.lock().expect("counter mutex poisoned");
    println!("shared counter: {count}");
}
