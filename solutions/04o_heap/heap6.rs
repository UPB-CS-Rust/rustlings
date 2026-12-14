fn main() {
    let mut v = vec![1, 2, 3];

    // Copy the value instead of keeping a reference into the vector.
    let first = v[0];

    v.push(4);

    println!("The first element is {first}");
    assert_eq!(first * 10, 10);
    assert_eq!(v.len(), 4);
}
