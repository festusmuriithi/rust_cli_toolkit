use std::io;

fn main() {
    let mut name = String::new();
    let mut goal = String::new();

    println!("👋 Welcome to the Rust Motivation CLI!");
    println!("----------------------------------------");

    println!("What is your name?");
    io::stdin()
        .read_line(&mut name)
        .expect("Failed to read name");

    println!("What is one goal you are working on?");
    io::stdin()
        .read_line(&mut goal)
        .expect("Failed to read goal");

    println!("\n✨ {} — keep pushing towards '{}'!", 
             name.trim(), 
             goal.trim());

    println!("Rust believes in memory safety... and so do you 🚀");
}

