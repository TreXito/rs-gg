use std::io;
use std::cmp::Ordering;

use rand::prelude::*;

fn main()
{
	let mut i = 0;
	let mut secret_numbers = [0; 3]; // todo make 3 turn guessing game

	loop
	{
		println!("Guess the current number!");
		secret_numbers[i] = rand::rng().random_range(1..=10);

		loop
		{
			println!("Please input your guess.");

			let mut guess = String::new();
			io::stdin()
				.read_line(&mut guess)
				.expect("Failed to read line.");
				println!();

			let guess: u32 = match guess.trim().parse()
			{
				Ok(num) => num,
				Err(_) => continue,
			};

			println!("You guessed: {guess}");

			match guess.cmp(&secret_numbers[i])
			{
				Ordering::Less => println!("Too little!\n"),
				Ordering::Equal => 
				{
					println!("You win!");
					i+= 1;
					break;
				}
				Ordering::Greater => println!("Too much!\n"),
			}
		}
	if i == 3
	{
		break;
	}
	}
}