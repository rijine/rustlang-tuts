use rand::Rng;
use std::{cmp::Ordering, io};

fn main() {
    println!("Guess the number");
    let secret_number: u32 = rand::rng().random_range(1..=100);
    // println!("The secret number is: {}", secret_number);

    let mut count = 0;

    loop {
        println!("Input your guess: ");
        count += 1;

        let mut guess: String = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Failed to read line");

        let guess: u32 = guess.trim().parse().expect("Please type a valid number!");

        match guess.cmp(&secret_number) {
            Ordering::Less => println!("->Too small"),
            Ordering::Greater => println!("->Too big"),
            Ordering::Equal => {
                println!("-> You guessed it: {} (tries = {})", guess, count);
                break;
            }
        }
    }
}
