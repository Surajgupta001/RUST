fn main () {
    // Integer data types
    let age: u32 = 21; // Unsigned 32-bit integer
    let height: i32 = 175; // Signed 32-bit integer

    // Floating-point data types
    let cgpa: f32 = 8.5; // 32-bit floating-point number

    // Boolean data type
    let is_learning_rust: bool = true;

    // Character data type
    let initial: char = 'S';

    // String data type
    let name: &str = "Suraj";

    // Tuple data type
    let person: (&str, u32, f32) = (name, age, cgpa);

    // Array data type
    let scores: [i32; 5] = [80, 85, 90, 95, 100];

    // Printing the values
    println!("Age: {}", age);
    println!("Height: {}", height);
    println!("CGPA: {}", cgpa);
    println!("Is learning Rust: {}", is_learning_rust);
    println!("Initial: {}", initial);
    println!("Name: {}", name);
    println!("Person: {}, {}, {}", person.0, person.1, person.2);
    println!("Scores: {:?}", scores);
}