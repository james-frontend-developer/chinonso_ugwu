use std::io;

fn main() {
    println!(" Temperature Converter");
    println!("Enter a temperature (e.g. 36.5C or 100F):");

    let mut input = String::new();
    io::stdin()
        .read_line(&mut input)
        .expect("Failed to read input");

    let input = input.trim().to_uppercase();

    if input.ends_with("C") {
        // Convert Celsius → Fahrenheit
        let value = parse_temperature(&input, 'C');
        match value {
            Some(c) => {
                let f = celsius_to_fahrenheit(c);
                
                
                
                println!("Temperature: {:.2}C", c);
                println!("Converted: {:.2}F", f);
            }


            None => println!(" Invalid Celsius value."),
        }
    } else if input.ends_with("F") {
        // Convert Fahrenheit → Celsius
        
        
        let value = parse_temperature(&input, 'F');
        
        
        
        match value {
            Some(f) => {
                let c = fahrenheit_to_celsius(f);
                println!("Temperature: {:.2}F", f);
                println!("Converted: {:.2}C", c);
            }
            None => println!(" Invalid Fahrenheit value."),
        }
    } else {
        println!("Please include unit 'C' or 'F' (e.g., 36.5C or 100F).");
    }
}

fn parse_temperature(input: &str, _unit: char) -> Option<f64> {
    let number_part = &input[..input.len() - 1];
    number_part.parse::<f64>().ok()
}

fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}

fn fahrenheit_to_celsius(f: f64) -> f64 {
    (f - 32.0) * 5.0 / 9.0
}
