[![Review Assignment Due Date](https://classroom.github.com/assets/deadline-readme-button-22041afd0340ce965d47ae6ef1cefeee28c7c493a6346c4f15d667ab976d596c.svg)](https://classroom.github.com/a/VIVQWJOt)
# DS 210 Homework 2: Guessing Game Variations

In this assignment, you will build on the guessing game we developed in the "Hello Rust" and
"Hello VSCode" lectures to have the computer play itself and use two guessing strategies:
random guessing and simple binary search.

There's a lot going on in this assignment, and we don't expect you to understand everything, but
you should be able to complete it with just a little bit of reference lookup and VSCode code hinting.
And of course reach out on Piazza or go to the numerous office hour options we provide.

Below are instructions and more about the starter code.

## Instructions

### Submitting

We have invited you to a GitHub Classroom assignment - you now have a starter repo that you should work in to complete your assignment. Please submit your assignment to mark it as finished / ready for grading.

### Due Date

The due date will be announced on Piazza. You can submit up to 48 hours late to receive up to 80% credit.

### Citing your sources 

You must adhere to all course policies, including the policies on collaboration, academic honesty, and AI use.  In particular, if you collaborated with other students or used AI while working on the assignment, you must cite who/what you used as sources in your writeup and explain briefly how you used them.

### What we're looking for 

We will grade coding problems with equal weight towards solution correctness, process (ie "showing your work" / code history / quality and number of commits), and best practices.  For best practices, we may leave comments on your assignment after your submission with recommendations for improvement, and if you push an update in response to those recommendations you will receive full credit for that portion of the problem.  Similarly, to receive full credit on non-coding problems make sure to explain your process and reasoning, not just your final solution.

### Repository Setup

In the starter repo, you will see the following directory structure and files:

```
.
├── Cargo.lock
├── Cargo.toml
├── README.md
└── src
    ├── main.rs
    └── q1
        └── mod.rs
```

It is a standard `cargo new` type repository arrangement.

We've provided code in `src/main.rs` to run all the functions, so for this assignment
you job is to complete the functions that are `src/q1/mod.rs`.

In `src/q1/mod.rs`, we've provided the "function signatures" or `fn` line of code specifying
its inputs and outputs.  It's your job to fill in these functions.

For example, the signature:

```rust
pub fn make_random_guess(low: i32, high: i32) -> i32 {
```

tells you that the function is passed two variables, `low` and `high`, each are
32-bit integers, and the return value (denoted by `-> i32`) should also be a 32-bit
integer.

There is partial code in the functions that are surrounded by `/*` and `*/`, which is a way
of commenting out all lines between `/*` and `*/`. Remove those lines and complete the function code.

### Tests (and autograding for correctness)

To check your answer (and get a preview of your "correctness" grade for the assignment) you can run `cargo test` on the whole project or `cargo test make_random_guess` (for example) to run tests on a particular function.  At the bottom of this file there is also a summary table of all tests that will run and their points values.

Of course you can also `cargo run` to execute starting with the main function.

### Git Workflow Requirements

**Branching**

1. Create a separate feature branch for each subproblem (5 branches)
2. Implement each subproblem entirely on its feature branch
3. Merge each feature branch back to `main` when complete so that all parts of the problem are visible in `main`

**Commit Requirements:**

1. Make at least 2 meaningful commits per subproblem (minimum 10 total commits)
2. Use clear, descriptive commit messages
3. Commits should represent logical units of work (e.g., "Add user input validation", "Implement binary search logic")
4. Do not commit all changes at once - show your development process!

***README Requirements:***

1. Replace this README.md with your own new file (rename this file if you want to preserve it).
2. Include an overview of your solution, documenting any assumptions or design decisions you made
3. Comment on the relative effectiveness of the random and optimal strategies.  Is our midpoint strategy truly optimal? Do you think you could you do *worse* than the random strategy?
4. Add a brief reflection on what you learned while working through the assignment

## Problem 1 - Compare the effectiveness of guessing game strategies

In this problem, you are going to build two "auto-guessers" to play the guessing game for you.  The most critical methods to implement for these are:

### Subproblem 1: Guessing strategies

```rust
pub fn make_random_guess(low: i32, high: i32) -> i32  // random guess 
pub fn make_good_guess(low: i32, high: i32) -> i32  // optimal guess (~midpoint)
```

After implementation, these tests should pass.

```bash
cargo test make_random_guess_bounds_and_diversity
cargo test make_good_guess_test_cases
```

### Subproblem 2: Update range

Then to play the game, the auto-guesser will need to keep track of how the information they get back should update what they believe to be the new range of possible values.

You will supply numerical `guess` and `response` hint which
will be one of `higher`, `lower` or `correct`.

```rust
pub fn update_range(guess: i32, response: &str, low: i32, high: i32) -> (i32, i32)
```

After implementation, the following shold pass:

```bash
cargo test update_range_test_cases
```

### Subproblem 3: Secret-keeper

On the other hand, the secret-keeper needs to be able to generate a secret number given a range, and answer whether their number is higher, lower, or matches a guess:

```rust
pub fn generate_secret_number(min: i32, max: i32) -> i32
pub fn give_response_to_guess(guess: i32, secret_number: i32) -> String // should return "higher", "lower", or "correct"
```

```bash
cargo test generate_secret_number_bounds_and_diversity
cargo test give_response_to_guess_test_cases
```

### Subproblem 4: Game functions

Putting these together, you will create functions to playing a game with each type of guesser, returning the number of guesses it took to find the correct answer:

```rust
pub fn play_game_with_good_guesser(min: i32, max: i32) -> i32
pub fn play_game_with_random_guesser(min: i32, max: i32) -> i32
```

```bash
cargo test play_game_with_good_guesser_num_rounds
cargo test play_game_with_random_guesser_num_rounds
```

### Subproblem 5: Strategy comparisons

Finally, include a function that simulates rounds with each type of guesser and reports the average (mean) number of guesses for the good guesser and the random guesser respectively .

```rust
pub fn run_strategy_comparisons(min: i32, max: i32, num_rounds: usize) -> (f64, f64)
```

```bash
cargo test run_strategy_comparisons_converges_reasonably
```

## Autograder Test Cases

| Name                                            | Points | Description                                                                                      |
|-------------------------------------------------|--------|--------------------------------------------------------------------------------------------------|
| `make_random_guess_bounds_and_diversity`        | 1      | Checks that make_random_guess stays in bounds and produces diverse values.                       |
| `make_good_guess_test_cases`                    | 1      | Ensures make_good_guess correctly returns the midpoint in several cases.                         |
| `update_range_test_cases`                       | 1      | Ensures update_range updates bounds correctly for higher, lower, correct, and invalid responses. |
| `generate_secret_number_bounds_and_diversity`   | 1      | Checks that generate_secret_number stays in bounds and produces diverse values.                  |
| `give_response_to_guess_test_cases`             | 1      | Ensures give_response_to_guess returns "higher", "lower", or "correct" appropriately.            |
| `play_game_with_good_guesser_num_rounds`        | 1      | Ensures the good guesser never takes more than 7 guesses on [1,100].                             |
| `play_game_with_random_guesser_num_rounds`      | 1      | Ensures the random guesser converges to an average between 7 and 8 guesses.                      |
| `run_strategy_comparisons_converges_reasonably` | 1      | Ensures run_strategy_comparisons gives plausible averages and shows good < random.               |
| `COMMIT_COUNT_1`                                | 1      | Ensures at least 2 commits.                                                                      |
| `COMMIT_COUNT_2`                                | 1      | Ensures at least 4 commits.                                                                      |
| `COMMIT_COUNT_3`                                | 1      | Ensures at least 6 commits.                                                                      |
| `COMMIT_COUNT_4`                                | 1      | Ensures at least 8 commits.                                                                      |
| `COMMIT_COUNT_5`                                | 1      | Ensures at least 10 commits.                                                                      |
