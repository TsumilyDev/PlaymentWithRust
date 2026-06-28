use core::panic;
use std::io::Write;
use std::io::stdin;
use rand;

/* A few lessons

Even if you will not reuse a function, it can be easier to seperate steps, so the main function shows the steps taken, and doesn't have too much of the logic itself. The logic should be in contained and labeled steps(other functions) that get called from the main function. This usage of functions allows to make more procedural and easy-to-follow code. Due to Rust optimizations, this doesn't actually give any overhead, so it is safe to do performance-wise too. This way of operating also keeps the main-scope clean.

*/


// Main just strings together the work done by the functions, making the code very easy to follow.
fn main() {
    let user_name: &str = get_user_name();
    let operation_sign: &str = get_operation(&user_name);
    let questions_to_be_generated: i32 = get_questions_to_be_generated(&user_name);
    print_worksheet(&user_name, &operation_sign, &questions_to_be_generated);
    return;
}


fn print_worksheet(user_name: &str, operation_sign: &str, questions_to_be_generated: &i32) {
    let mut count: i32 = 0;
    while !(count > *questions_to_be_generated) {
        count += 1;

        let random_number_one: i32 = rand::random_range(0..750);
        let random_number_two: i32 = rand::random_range(0..750);

        print!("{} {} {}\n", random_number_one, operation_sign, random_number_two);
    }

    print!("Done! {}, all {} of your questions have been printed!\n", user_name, questions_to_be_generated);
}


fn get_operation(user_name: &str) -> &str {
    print!("Welcome, {}! \
            What do you want to do today? Here are the following options:\n\
            - Subtraction\n\
            - Addition\n\
            - Multipication\n\
            - Division\n\
    ", user_name);

    let user_choice: String = loop {
        let mut user_choice: String = String::new();
        stdin().read_line(&mut user_choice).unwrap();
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

    let operation_sign: &str;
    match user_choice.as_str() {
        "division" => operation_sign = "/",
        "subtraction" => operation_sign = "-",
        "addition" => operation_sign = "+",
        "multipication" => operation_sign = "*",
        _ => panic!()
    }
    return operation_sign
}


fn get_user_name() -> &str {
    print!("Hello, World! What is your name? ");
    std::io::stdout().flush().unwrap();

    let mut user_name: String = String::new();
    stdin().read_line(&mut user_name).unwrap();
    let user_name: &str = user_name.trim();

    // This means that the program could crash if a number is too big for i8 to contain. Consider filtering the numbers accepeted.
    let mut count: i8 = 0;
    let mut cased_user_name: String = String::new(); 
    for letter in user_name.chars() {
        count += 1;
        if count == 1 {
            cased_user_name.push(letter.to_ascii_uppercase());
            continue; 
        }

        cased_user_name.push(letter.to_ascii_lowercase());
    }
    return cased_user_name.as_str();
}


fn get_questions_to_be_generated(user_name: &str) -> i32 {
    print!("{}, how many questions do you want to generate?\n", user_name);
    loop {
        let mut questions_to_be_generated: String = String::new();
        stdin().read_line(&mut questions_to_be_generated).unwrap();
        questions_to_be_generated = String::from(questions_to_be_generated.trim());

        let questions_to_be_generated: Result<i32, std::num::ParseIntError> = questions_to_be_generated.parse::<i32>();

        if questions_to_be_generated.is_err() {
            print!("You have enter a whole number!\n");
            continue;
        };

        return questions_to_be_generated.unwrap();
    };
}
