//! Put all code for individual functions here!

use rand::Rng; // at top 
use std::cmp::Ordering;

/// Generates a random guess within a given range.
///
/// # Arguments
/// * `low` - The lower bound of the range (inclusive)
/// * `high` - The upper bound of the range (inclusive)
///
/// # Returns
/// * A random integer between `low` and `high`

pub fn make_random_guess(low: i32, high: i32) -> i32 {
    let mut rng = rand::thread_rng(); // Create a random number generator
    rng.gen_range(low..=high) // Return a random number within the range

}

/// Makes a "smart" guess by picking the midpoint of the range.
/// This mimics a binary search strategy.
///
/// # Arguments
/// * `low` - Current lower bound
/// * `high` - Current upper bound
///
/// # Returns
/// * The midpoint value between `low` and `high`

pub fn make_good_guess(low: i32, high: i32) -> i32 {

    use rand::Rng;
    (low+high)/2 // Return the midpoint

    */
}

/// Updates the guessing range based on the response to the last guess.
///
/// # Arguments
/// * `guess` - The last number guessed
/// * `response` - Feedback: "higher", "lower", or "correct"
/// * `low` - Current lower bound
/// * `high` - Current upper bound
///
/// # Returns
/// * A tuple of the updated (low, high) bounds

pub fn update_range(guess: i32, response: &str, low: i32, high: i32) -> (i32, i32) {

    match response {
        "higher" => (guess +1, high), // Secret is higher → shift low up
        "lower" => (low, guess-1), // Secret is lower → shift high down
        "correct" => (low, high), // No change if guess is correct
        _ => (low, high), // Default case (invalid response)
    }
 
}

/// Randomly generate a secret number between the min and max (inclusive)
/// 
/// ### Arguments
/// * min, max (integers)
/// 
/// ### Return Values
/// * secret_number (integer)
/// 
/// ### Test Case
/// `cargo test generate_secret_number_bounds_and_diversity`
/// Generates a secret number within the given range [min, max].
pub fn generate_secret_number(min: i32, max: i32) -> i32 {
    let mut rng = rand::thread_rng();
    rng.gen_range(min..=max)
}


/// Compares the guess with the secret number and returns feedback.
///
/// # Arguments
/// * `guess` - The number being guessed
/// * `secret_number` - The target number
///
/// # Returns
/// * A string: "higher", "lower", or "correct"
pub fn give_response_to_guess(guess: i32, secret_number: i32) -> String {
    
    if guess < secret_number {
        return "higher".to_string()
    } else if guess > secret_number {
        return "lower".to_string()
    } else {
        return "correct".to_string()
    }

}

/// Plays a full guessing game using the midpoint (good) strategy.
///
/// # Arguments
/// * `min` - Minimum possible number
/// * `max` - Maximum possible number
///
/// # Returns
/// * Number of guesses taken to reach the correct number
pub fn play_game_with_good_guesser(min: i32, max: i32) -> i32 {
    
    let secret= generate_secret_number(min, max);  // Secret number
    let mut low = min;
    let mut high = max;
    let mut guesses = 0;

    loop {
        guesses +=1; // Increment guess count
        let guess = make_good_guess(low, high); // Make midpoint guess
        let response =  give_response_to_guess(guess,secret); // Get feedback
        
        if response == "correct" {
            break;
        }
        let (new_low, new_high) = update_range(guess, &response, low, high);
        low = new_low;
        high = new_high;
    }

    guesses // Return total number of guesses

}

/// Plays a full guessing game using random guesses.
///
/// # Arguments
/// * `min` - Minimum possible number
/// * `max` - Maximum possible number
///
/// # Returns
/// * Number of guesses taken to find the correct number

pub fn play_game_with_random_guesser(min: i32, max: i32) -> i32 {
    
    let secret = generate_secret_number(min, max);
    let mut low = min;
    let mut high = max;
    let mut guesses = 0;

    loop {
        guesses += 1;
        let guess = make_random_guess(low, high); // Random guess
        let response = give_response_to_guess(guess, secret); // Feedback

        if response == "correct" {
            break; // Found the secret number
        }

        // Adjust guessing range based on feedback
        let (new_low, new_high) = update_range(guess, &response, low, high);
        low = new_low;
        high = new_high;
    }
    guesses  // Return total number of guesses

}


/// Runs multiple rounds of both strategies and compares their average performance.
///
/// # Arguments
/// * `min` - Minimum number for range
/// * `max` - Maximum number for range
/// * `num_rounds` - Number of games to simulate
///
/// # Returns
/// * A tuple: (average guesses for good strategy, average guesses for random strategy)
/// Runs multiple rounds of the game with both strategies:
pub fn run_strategy_comparisons(min: i32, max: i32, num_rounds: usize) -> (f64, f64) {
    
    let mut total_good = 0;
    let mut total_random = 0;

    for _ in 0..num_rounds {
        total_good += play_game_with_good_guesser(min, max);
        total_random += play_game_with_random_guesser(min, max);
    }
    (
        total_good as f64 / num_rounds as f64,
        total_random as f64 / num_rounds as f64,
    )
    // Compute and return averages
    
    }

// !---------------------DO NOT REMOVE THIS LINE. THIS SETS UP THE `cargo test` TEST CASES ---------------------------
#[cfg(test)]
pub mod tests;
