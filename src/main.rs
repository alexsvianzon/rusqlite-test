// main.rs

use rusqlite::{Connection, Result};
use std::io;

struct Task {
    id: Option<i32>, // might not use this value during construction of Task while querying the
                     // sqlite table
    description: String,
    details: String,
}

fn get_input(prompt: String) -> String {
    let mut input = String::new();
    println!("{prompt}");
    io::stdin()
        .read_line(&mut input)
        .expect("Did not recieve and answer.");

    input
        .trim()
        .to_string()
}

fn add_task(conn: &Connection) -> Result<()> {
    let mut task = Task {
        id: Some(1),
        description: String::new(),
        details: String::new(),
    };

    task.description = get_input("Name of the task?".to_string());
    task.details = get_input("Optional: add details about the task.".to_string());

    conn.execute(
        "INSERT INTO tasks (desc, details) VALUES (?1, ?2)",
        (&task.description, &task.details),
    )?;

    Ok(())
}

fn list_tasks(conn: &Connection) -> Result<()> {
    let mut statement = conn.prepare("SELECT id, desc, details FROM tasks")?;
    let task_iterable = statement.query_map([], |row| {
        Ok(Task {
            id: row.get("id")?,
            description: row.get("desc")?,
            details: row.get("details")?,
        })
    })?;

    for task in task_iterable {
        let task_uw = task.unwrap();
        println!("Task: {}. Details: {}. \n", task_uw.description, task_uw.details);
    }

    Ok(())
}

fn main() -> Result<()> {
    let conn = Connection::open("./tasks.db")?; // opens/creates a file relative to the working
                                                // directory (pwd)

    conn.execute(
        "CREATE TABLE IF NOT EXISTS tasks (
            id INT PRIMARY KEY,
            desc TEXT NOT NULL,
            details TEXT
        )",
        ()
    )?;
    
    let mut input = String::new();

    loop {
        input = String::new();
        println!(
            "What do you wish to do?
            1. Add a task
            2. List tasks
            3. Quit");

        io::stdin()
            .read_line(&mut input)
            .expect("Did not recieve an answer.");
        
        input = input.trim().to_string();

        match input {
            val if val == "1".to_string() => add_task(&conn)?,
            val if val == "2".to_string() => list_tasks(&conn)?,
            val if val == "3".to_string() => break,
            _ => println!("Entered an invalid command!"),
        }
    }

    Ok(())
}
