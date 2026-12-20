#[derive(Debug)]
struct Task {
    title: String,
    state: State,
}

#[derive(Debug)]
enum State {
    Todo,
    Done { minutes: u32 },
}

fn main() {
    let tasks = [
        Task {
            title: "Learn borrowing".into(),
            state: State::Todo,
        },
        Task {
            title: "Run an example".into(),
            state: State::Done { minutes: 5 },
        },
    ];
    for task in &tasks {
        match &task.state {
            State::Todo => println!("{}: not started", task.title),
            State::Done { minutes } => println!("{}: {minutes} minutes", task.title),
        }
    }
    let first = tasks.first();
    if let Some(task) = first {
        println!("First: {}", task.title);
    }
}
