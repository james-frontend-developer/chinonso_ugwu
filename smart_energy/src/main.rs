use std::io;

fn main() {
    println!("Enter your energy consumption in kilo watts /hour:");

    let mut input = String::new();
    io::stdin().read_line(&mut input).expect("Failed to read input");

    let consumption: f64 = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Please enter a valid number!");
            return;
        }
    };

    let rate = if consumption > 200.0 {
        30.0
    } else if consumption > 100.0 {
        25.0
    } else {
        20.0
    };

    let total = consumption * rate;

    println!("----------------------------------");


    println!("Energy Consumption: {:.2} kWh", consumption);


    println!("Rate Applied: N{:.2} per kWh", rate);


    println!("Total Bill: N{:.2}", total);

    
    println!("----------------------------------");
}
