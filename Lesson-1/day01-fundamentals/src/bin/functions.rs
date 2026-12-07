fn greet(name: &str) {
    println!("Hello, {}!", name);
}

fn add(a: i32, b: i32) -> i32 {
    a + b
}

fn calculate_total(price: f64, quantity: u32) -> f64 {
    price * quantity as f64
}

// Driver code - main function
fn main() {
    let name = "Suraj";
    greet(name);

    let sum = add(5, 10);
    println!("Sum: {}", sum);

    let total = calculate_total(19.99, 3);
    println!("Total: ${:.2}", total);
}