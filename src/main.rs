fn main() {
    println!("{} days", 31);

    // using positional arguments
    println!("{0}, this is {1}. {1}, this is {0}.", "Alice", "Bob");

    // using name arguments
    println!("{subject} {verb} {object}.",
        object="the lazy dog",
        subject="the quick brown fox",
        verb="jumps over");

    // using different formats
    println!("Base 10 : {}", 12345);  // decimal
    println!("Base 2  : {:b}",12345); // binary
    println!("Base 8  : {:o}",12345); // octal
    println!("Base 16 : {:x}",12345); // hexadecimal
    
    // right justify
    println!("{number:>5}", number=1);


}
