use std::io;
use rand::Rng;

fn main(){ 
    println!("Guess the number(0-10)!");
    println!("Please input your guess : ");
    let mut guess = String::new();
    io::stdin()
    .read_line(&mut guess)
    .expect("Failed operation!");
    println!("You guessed : {}",guess.trim());
    let secret_number = rand::rng().random_range(0..=10);
    println!("The secret_number : {}",secret_number);
}