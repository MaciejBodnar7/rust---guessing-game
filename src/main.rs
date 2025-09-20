use rand::Rng;
use std::{cmp::Ordering, io};

fn main() {
    println!("Guess the number!");
    println!("____________");
    println!("------------");

    let secretnumber = rand::rng().random_range(1..=100);

    loop {
        println!("Please input your number!");
        let mut guess = String::new();
        io::stdin()
            .read_line(&mut guess)
            .expect("Faild to read line");

        let guess: u32 = match guess.trim().parse() {
            Ok(num) => num,
            Err(_) => continue,
        };

        match guess.cmp(&secretnumber) {
            Ordering::Equal => {
                println!("You guessed and won!");
                break;
            }
            Ordering::Greater => println!("Too big!"),
            Ordering::Less => println!("Too low!"),
        }
    }
}
