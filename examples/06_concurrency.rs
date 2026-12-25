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
    let worker = thread::spawn(move || values.iter().sum::<i32>());
    let sum = worker.join().expect("sum worker panicked");
    println!("sum from worker: {sum}");
}

fn channel_example() {
    let (sender, receiver) = mpsc::channel();
    let worker = thread::spawn(move || {
        sender
            .send(String::from("hello from worker"))
            .expect("receiver disconnected");
    });

    let message = receiver.recv().expect("sender disconnected");
    worker.join().expect("message worker panicked");
    println!("received: {message}");
}

fn mutex_example() {
    let counter = Arc::new(Mutex::new(0));
    let mut workers = Vec::new();

    for _ in 0..3 {
        let counter = Arc::clone(&counter);
        workers.push(thread::spawn(move || {
            for _ in 0..1_000 {
                let mut count = counter.lock().expect("counter mutex poisoned");
                *count += 1;
            }
        }));
    }

    for worker in workers {
        worker.join().expect("counter worker panicked");
    }
    let count = counter.lock().expect("counter mutex poisoned");
    println!("shared counter: {count}");
}
