fn main(){
    println!("Guess the number: ");
    let mut guess=String::new();
    std::io::stdin()
    .read_line(&mut guess)
    .expect("Failed operation!");
println!("You guessed : {guess}");
}