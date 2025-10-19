fn main() {
    println!("{} days", 31);

    // using positional arguments
    println!("{0}, this is {1}. {1}, this is {0}.", "Alice", "Bob");

    // using name arguments
    println!("{subject} {verb} {object}.",
        object="the lazy dog",
        subject="the quick brown fox",
        verb="jumps over");
}
