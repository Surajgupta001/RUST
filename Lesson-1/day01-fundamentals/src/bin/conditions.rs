fn main () {
    let number = 10;

    // Using match statement to check the value of number
    match number {
        1 => println!("The number is one."),
        2 => println!("The number is two."),
        3 => println!("The number is three."),
        _ => println!("The number is not one, two, or three."),
    }

    // Using if-else statements to check if the number is positive, negative, or zero
    if number > 0 {
        println!("The number is positive.");
    } else if number < 0 {
        println!("The number is negative.");
    } else {
        println!("The number is zero.");
    }

    let age = 21;

    // Using match statement to categorize age
    match age {
        0..=12 => println!("You are a child."),
        13..=19 => println!("You are a teenager."),
        20..=64 => println!("You are an adult."),
        _ => println!("You are a senior citizen."),
    }

    // Using if-else statements to check voting eligibility
    if age >= 18 {
        println!("You are eligible to vote.");
    } else {
        println!("You are not eligible to vote.");
    }
}