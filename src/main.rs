use rand::RngExt;
use std::{cmp::Ordering, io};

/// Reads a line from stdin and tries to parse it as `u32`.
fn read_guess() -> Result<u32, &'static str> {
    let mut guess = String::new();

    io::stdin()
        .read_line(&mut guess)
        .map_err(|_| "Failed to read line")?;

    guess
        .trim()
        .parse()
        .map_err(|_| "Please type a valid integer")
}

/// Core game loop – returns when the correct number is guessed.
fn play_game(secret: u32) {
    loop {
        println!("Please input your guess (0‑100):");

        let guess = match read_guess() {
            Ok(num) => num,
            Err(msg) => {
                println!("{msg}");
                continue;
            }
        };

        println!("You guessed: {guess}");

        match guess.cmp(&secret) {
            Ordering::Less => println!("Too low!"),
            Ordering::Greater => println!("Too high!"),
            Ordering::Equal => {
                println!("🎉 You guessed it right!");
                break;
            }
        }
    }
}

fn main() {
    println!("Guess the number…");

    // ⚡ Generate the secret in the inclusive 0..=100 range.
    let secret_number = rand::rng().random_range(0..=100);

    play_game(secret_number);
}
