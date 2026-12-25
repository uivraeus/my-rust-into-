use std::fmt::Display;

fn show<T: Display>(value: T) {
    println!("{value}");
}

fn main() {
    let values = [1, 2, 3, 4, 5];
    let squared_odd: Vec<i32> = values
        .iter()
        .copied()
        .filter(|value| *value % 2 == 1)
        .map(|value| value * value)
        .collect();
    show(format!("squared odd values: {squared_odd:?}"));
    println!("original is still available: {values:?}");

    //won't work
    //show(vec![1, 2])

    use std::collections::BTreeMap;
    let mut count = BTreeMap::new();
    for word in ["a", "b", "a"] {
        *count.entry(word).or_insert(0) += 1;
    }
    assert_eq!(count.get("a"), Some(&2));
    assert_eq!(count.get("b"), Some(&1));
    assert_eq!(count.get("c"), None);

    let owned_test_values = values.to_vec();
    let halved_even: Vec<i32> = owned_test_values
        .into_iter()
        .filter(|value| *value % 2 == 0)
        .map(|value| value / 2)
        .collect();
    show(format!("halved even values: {halved_even:?}"));
    //println!("original owned Vec is are NOT still available: {owned_test_values:?}");
    println!("original owned Vec is NOT still available");
    println!("but original array is available as it implements the Copy trait: {values:?}");
}
