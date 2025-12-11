use std::io;

fn main() {
    println!("=== SIMPLE TO-DO LIST ===");

    let mut tasks: Vec<String> = Vec::new();

    loop {
        println!("\n1. Add task");
        println!("2. Show tasks");
        println!("3. Exit");
        print!("Enter choice: ");

        // flush output
        use std::io::Write;
        std::io::stdout().flush().unwrap();

        let mut choice = String::new();
        io::stdin().read_line(&mut choice).unwrap();

        match choice.trim() {
            "1" => {
                println!("Enter task:");
                let mut task = String::new();
                io::stdin().read_line(&mut task).unwrap();
                tasks.push(task.trim().to_string());
                println!("Task added!");
            }
            "2" => {
                println!("\nYour Tasks:");
                for (i, task) in tasks.iter().enumerate() {
                    println!("{}: {}", i + 1, task);
                }
            }
            "3" => {
                println!("Goodbye!");
                break;
            }
            _ => println!("Invalid choice."),
        }
    }
}

