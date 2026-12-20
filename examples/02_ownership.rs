fn describe(text: &str) {
    println!("{text} ({} bytes)", text.len());
}

fn add_world(text: &mut String) {
    text.push_str(", world");
}

fn main() {
    let mut greeting = String::from("hello");
    describe(&greeting);
    add_world(&mut greeting);
    describe(&greeting);

    let moved = greeting;
    // `greeting` is no longer usable here; `moved` owns the allocation.
    let independent_copy = moved.clone();
    println!("{moved} / {independent_copy}");
}
