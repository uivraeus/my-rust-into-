fn describe(text: &str) {
    println!("{text} ({} bytes)", text.len());
}

fn add_world(text: &mut String) {
    text.push_str(", world");
}

fn sum_all(numbers: &[i32]) -> i32 {
    numbers.iter().sum()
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

    let numbers = [1, 2, 3, 4, 5];
    let total = sum_all(&numbers);
    println!("Sum of array {numbers:?}: {total}");

    let vector_numbers = vec![1, 2, 3, 4, 5];
    let total_vector = sum_all(&vector_numbers);
    println!("Sum of vector {vector_numbers:?}: {total_vector}");  
}
