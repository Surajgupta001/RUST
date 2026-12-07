fn main () {
    let student_name: &str = "Suraj";

    let marks: [u32; 5] = [85, 90, 78, 92, 88];

    let total_marks: u32 = marks.iter().sum();

    let length = marks.len() as f32 * 100.0;

    let percentage: f32 = (total_marks as f32 / length) * 100.0;

    let passed = marks.iter().all(|&mark| mark >= 40);

    println!("======== Student Result ========");
    println!("Students Name: {}", student_name);
    println!("Marks: {:?}", marks);
    println!("Total Marks: {}", total_marks);
    println!("Percentage: {:.2}%", percentage);

    if passed {
        println!("Result: Passed");
    } else {
        println!("Result: Failed");
    }

    println!("Successfully calculated the student result.");
}