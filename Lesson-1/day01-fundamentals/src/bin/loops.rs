fn main () {
    println!("For loop:");

    for number in 1..=5 {
        println!("Number: {}", number);
    }

    println!("\nWhile loop:");
    
    let mut counter = 1;

    while counter <= 5 {
        println!("Counter: {}", counter);
        counter += 1;
    }

    println!("\nLoop:");

    let mut count = 1;

    loop {
        println!("Count: {}", count);

        if count == 3 {
            break;
        }

        count += 1;
    }
}