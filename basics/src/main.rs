use std::io; //must have if you need console input on your programs

fn main() {
    let mut name: &str = "Guh"; // the "let" statement makes a variable name, the "mut" statement makes it so that the variable value is changeable (to specify a data type: "let example: <data_type> = <value>")
    let mut num: i8 = 69;
    let mut grade: char = 'D';
    println!("Huh: {}\nBuh: {}\nLuh: {}", name, num, grade); // to print said variable, you must use {} (which indicates a placeholder) and then state the variables you wanna use after
    name = "John"; // to change variable values, you must state the variable name first before making changes
    num = 21;
    grade = 'A';
    println!("\nName {}\nAge: {}\nGrade: {}", name, num, grade);

    const GAY_MARRIAGE: bool = true; // cannot use "mut" in a constant, constants cannot have its values changed.
    println!("\nIs Gay Marriage Legal?: {}", GAY_MARRIAGE);

    let a: f64 = 15.0;
    let b: f64 = 30.0;

    // you must let rust know how a value must be converted, this is because rust doesnt automatically convert like other languages does it.
    // converting a variable value to another data_type uses the "as" statement.
    // rounding off a number shall have the "round()" statement.
    // text to number conversion must have both "parse()" and "unwrap()" statements to convert a string to an integer or float.
    // numbers to text however, uses a "to_string()" statement
    println!("\nSum of a + b: {}", a + b);

    let sum = a as i64 + b as i64;
    println!("\nSum of a + b (converted to integer 64bit): {}", sum);

    let text: &str = "98";
    let converted_to_number: i32 = text.parse().unwrap();
    println!("\nUnconverted value: {}", text);
    println!("Converted text to number: {}", converted_to_number);

    let a_thousand: i16 = 1000;
    let converted_to_text = a_thousand.to_string();
    println!("\nUnconverted value: {}", a_thousand);
    println!("Converted number to text: {}", converted_to_text);

    // assignment operators can be use to assign and update values, as such in this example
    let mut x: i8 = 15;
    println!("\nBase number: {}", x);
    x = 5;
    println!("Assigned as: {}", x);
    x += 12;
    println!("Assigned as and added with 12: {}", x);
    x -= 7;
    println!("Assigned as and decreased by 7: {}", x);
    x /= 5;
    println!("Assigned as and divided by 5: {}", x);
    x *= 3;
    println!("Assigned as and multiplied by: {}", x);

    // For logical operators, you may use && (AND), || (OR), ! (NOT)
    // Use it as such here.
    let admin_privileges: bool = false;
    let logged_in: bool = true;
    println!("\nIs admin?: {}", logged_in && !admin_privileges);
    println!("Is logged in?: {}", !logged_in);

    // Hardcoded Temperature checker as an example for rust math
    let temps = [30, 35, 40, 45, 25];
    println!("\nPossible Temperatures today: {:?}", temps);
    let array_size = temps.len() as usize; // usize means an unsigned value (may be u32, or u64).
    let mut all_sum_val = 0;
    // for loop state to add each element on the array (hence the +=)
    for i in 0..array_size {
        all_sum_val += temps[i];
    }
    // divide all of the sum of the value to array size (make sure to make all_sum_val as usize so you can divide it to array_size whom is also an usize variable)
    let temps_mean = all_sum_val as usize / array_size;
    println!("Average Temperatures today: {}", temps_mean);
    // get the max value of the array for the highest temperature using iter(), max(), and unwrap() (just because the array is guaranteed as nonempty).
    let max_temp = temps.iter().max().unwrap();
    println!("Highest Temperature today: {}", max_temp);
    // get the max value of the array for the highest temperature using iter(), min(), and unwrap() (just because the array is guaranteed as nonempty).
    let min_temp = temps.iter().min().unwrap();
    println!("Highest Temperature today: {}", min_temp);

    // square root math on rust is as simple as passing a sqrt() statement to a variable
    // here is a simple demo of it
    let base_number: f64 = 50.0;
    println!(
        "\nSquare root of the variable 'base_number': {}",
        base_number.sqrt()
    );

    // you can also use "x to the power of y" on rust using the pow() or powi() (if you need decimals) statement when printing it out
    let second_base_number: i64 = 300;
    println!(
        "\n{} to the power of 5 is: {}",
        second_base_number,
        second_base_number.pow(5)
    );

    // there's also rounding off numbers in rust like the round() statement, the floor() statement, and the ceil() statement
    /*
     * round() = is for rounding off to the nearest whole number
     * floor() = is for rounding down
     * ceil() = is for rounding up
     */
    let unrounded_number: f64 = 45.9967534221;
    println!(
        "{} rounded off is {}",
        unrounded_number,
        unrounded_number.round() as f64
    );
    println!(
        "{} rounded down is {}",
        unrounded_number,
        unrounded_number.floor() as f64
    );
    println!(
        "{} rounded up is {}",
        unrounded_number,
        unrounded_number.ceil() as f64
    );

    // user input are a different can of worms than c, c++, or java, you really HAVE to declare it in order to actually do user input (make sure to have "use std:io;" for this part)
    // here is an example on how to do it
    println!("\nInput a text: ");
    let mut input_text = String::new();
    io::stdin()
        .read_line(&mut input_text)
        .expect("failed to  readline");
    println!("Here is your inputted text: {}", input_text);

    // for bools, you can compare values to get a boolean statement using comparison operators
    let age = 18;
    let is_legal = age >= 18;
    println!("Is the person watching 18+?: {}", is_legal);

    // Hardcoded code for grade checker as an example of if else and else if on rust!
    let mut grade1 = String::new(); // let user be able to input
    println!("Student's Average Grade?: ");
    io::stdin()
        .read_line(&mut grade1)
        .expect("failed to readline");
    // convert user input to an integer (float is better if decimals is needed)
    // (NOTE: trim() STATEMENT IS NEEDED OR RUST WILL PANIC AND FAIL)
    let grade1_converted: i32 = grade1.trim().parse().unwrap();
    // if else and else if statements
    if grade1_converted >= 90 {
        println!("Grade: A");
    } else if grade1_converted >= 80 {
        println!("Grade: B");
    } else if grade1_converted >= 70 {
        println!("Grade: C");
    } else {
        println!("Failed!");
    }
}

// snake_case is for variables, UPPER_SNAKE_CASE is for constants, and UpperCamelCase is for structs and enums.

// DATA TYPES
/*
 * i8 = integer 8bit (good for memory optimization if you dont need i32 for that variable)
 * u8 = unsinged integer 8bit (can't be negative)
 * i32 = integer 32bit
 * u32 = unsigned integer 32bit
 * i64 = integer 64bit
 * u64 = unsigned integer 64bit
 * f32 = float 32 bit (can store more than one decimal points)
 * f64 = float 64bit
 * char = character (can only store a single character)
 * bool = boolean (true or false)
 * &str = string
 */
