use core::panic;
use std::io::Write;
use std::io::stdin;
use rand;

fn main() {
    print!("Hello, World! What is your name? ");
    std::io::stdout().flush().unwrap();

    let user_name: &mut String = &mut String::new();
    stdin().read_line(user_name).unwrap();
    let user_name: &mut String = &mut String::from(user_name.trim());

    let count: &mut i8 = &mut 0;
    let proper_user_name: &mut String = &mut String::new(); 
    for letter in user_name.chars() {
        *count += 1;
        if *count == 1 {
            proper_user_name.push(letter.to_ascii_uppercase());
            continue; 
        }

        proper_user_name.push(letter);
    }
    let user_name= proper_user_name;


    print!("Welcome, {}! \
            What do you want to do today? Here are the following options:\n\
            - Subtraction\n\
            - Addition\n\
            - Multipication\n\
            - Division\n\
    ", user_name);

    let user_choice: String = loop {
        let user_choice: &mut String = &mut String::new();
        stdin().read_line(user_choice).unwrap();
        let user_choice: String = user_choice.to_lowercase();
        let user_choice: &str = user_choice.trim();

        if vec!["subtraction", "division", "addition", "multipication"].contains(&user_choice) {
            let user_choice: String = String::from(user_choice);
            break user_choice;
        }

        print!("You have to answer with one of the one of the listed operations. \
                Your input of `{}` is invalid.\n", user_choice);
    };
    
    print!("Interesting, seems like you want to do {} today!\n", user_choice);

    let operation_sign: &mut String = &mut String::new();
    match user_choice.as_str() {
        "division" => *operation_sign = String::from("/"),
        "subtraction" => *operation_sign = String::from("-"),
        "addition" => *operation_sign = String::from("+"),
        "multipication" => *operation_sign = String::from("*"),
        _ => panic!()
    }

    let count: &mut i32 = &mut 0;
    loop {
        *count += 1;

        let random_number_one: i32 = rand::random_range(0..750);
        let random_number_two: i32 = rand::random_range(0..750);

        print!("{} {} {}\n", random_number_one, operation_sign, random_number_two);

        if *count == 50 {
            break;
        }
    }

    return;
}