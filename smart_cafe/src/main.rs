use std::io;

fn main() {
    println!("☕ Welcome to Smart Café Billing System");
    println!("Enter your total bill amount (₦):");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let bill: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("⚠️ Invalid input. Please enter a numeric value.");
            return;
        }
    };

    let (discount_percent, final_bill) = calculate_discount(bill);

    println!("\nOriginal Bill: ₦{:.2}", bill);
    if discount_percent > 0.0 {
        println!("Discount Applied: {}%", discount_percent);
    } else {
        println!("Discount Applied: None");
    }
    println!("Final Bill: ₦{:.2}", final_bill);
}

fn calculate_discount(bill: f64) -> (f64, f64) {
    if bill > 10_000.0 {
        let discount = 0.15;
        (15.0, bill * (1.0 - discount))
    } else if bill > 5_000.0 {
        let discount = 0.10;
        (10.0, bill * (1.0 - discount))
    } else {
        (0.0, bill)
    }
}
