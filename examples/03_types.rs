#[derive(Debug)]
struct Task {
    title: String,
    state: State,
}

impl Task {
    fn is_done(&self) -> bool {
        matches!(self.state, State::Done { .. })
    }
}

#[derive(Debug)]
enum State {
    Todo,
    InProgress,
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
        Task {
            title: "Write tests".into(),
            state: State::InProgress,
        },
    ];
    for task in &tasks {
        if task.is_done() {
            print!("✅ ");            
        } else {
            print!("🕒 ");
        }
        match &task.state {
            State::Todo => println!("{}: not started", task.title),
            State::InProgress => println!("{}: in progress", task.title),
            State::Done { minutes } => println!("{}: {minutes} minutes", task.title),
        }
    }
    let first = tasks.first();
    if let Some(task) = first {
        println!("First: {}", task.title);
    }
}
