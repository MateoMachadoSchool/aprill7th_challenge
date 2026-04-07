/*
By: <Mateo Machado>
Date: 2026-04-07
Program Details: <You record all of the scoring activity at a basketball game. Points are scored by a 3-point shot, a 2-point field goal, or a 1-point free throw. You know the number of each of these types of scoring for the two teams: the Apples and the Bananas. Your job is to determine which team won, or if the game ended in a tie>
*/

use std::io;

fn main() {
        println!("Enter a number of 3 pointers for apples:"); // prompt for the user to enter amount of 3pters made by the apples
        let mut apples_3pt = String::new(); //takes the input and stores it in a variable
        io::stdin().read_line(&mut apples_3pt).expect("Failed to read line"); //reads the input and checks if the code worked, if not it will show a error message
        let apples_3pt: i32 = apples_3pt.trim().parse().expect("Please type a number!"); // removes the whitespace and converts it to an integar

         println!("Enter a number of 2 pointers for apples:"); 
        let mut apples_2pt = String::new(); 
        io::stdin().read_line(&mut apples_2pt).expect("Failed to read line"); 
        let apples_2pt: i32 = apples_2pt.trim().parse().expect("Please type a number!");

           println!("Enter a number of free throws made for apples:"); 
        let mut apples_1pt = String::new(); 
        io::stdin().read_line(&mut apples_1pt).expect("Failed to read line"); 
        let apples_1pt: i32 = apples_1pt.trim().parse().expect("Please type a number!");

        println!("Enter a number of 3 pointers for bananas:"); // prompt for the user to enter amount of 3pters made by the bananas
        let mut bananas_3pt = String::new(); //takes the input and stores it in a variable
        io::stdin().read_line(&mut bananas_3pt).expect("Failed to read line"); //reads the input and checks if the code worked, if not it will show a error message
        let bananas_3pt: i32 = bananas_3pt.trim().parse().expect("Please type a number!"); // removes the whitespace and converts it to an integar

         println!("Enter a number of 2 pointers for bananas:"); 
        let mut bananas_2pt = String::new(); 
        io::stdin().read_line(&mut bananas_2pt).expect("Failed to read line"); 
        let bananas_2pt: i32 = bananas_2pt.trim().parse().expect("Please type a number!");

           println!("Enter a number of free throws made for bananas:"); 
        let mut bananas_1pt = String::new(); 
        io::stdin().read_line(&mut bananas_1pt).expect("Failed to read line"); 
        let bananas_1pt: i32 = bananas_1pt.trim().parse().expect("Please type a number!");

        let apples_score = (apples_3pt *3) + (apples_2pt *2) + apples_1pt; // calculates the total score for the apples team
        let bananas_score = (bananas_3pt *3) + (bananas_2pt *2) +bananas_1pt; // calculates the total sore for the bananas team

        if apples_score > bananas_score {
            println!("The Apples team won! with {} points", apples_score); //apples score is higher than bananas score, print apple won with the amount of points they scored
        } else if bananas_score > apples_score {
            println!("The Bananas team won! with {} points", bananas_score); //same thing as the code above but for the bananas team
        } else {
            println!("The game ended in a tie! both had a score of {}",apples_score); // if the score is the same for both teams, it will print this text.
        }

}