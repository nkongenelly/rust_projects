use std::io::{self, Write};

/// Prompt the user and return a trimmed owned String.
/// Keeps prompting until a non-error input is received.
/// Does NOT validate the content — caller decides what is valid.
pub fn prompt_line(prompt: &str) -> String {
    loop {
        print!("{prompt}");
        io::stdout().flush().unwrap();

        let mut buf = String::new();
        match io::stdin().read_line(&mut buf) {
            Ok(_) => return buf.trim().to_string(),
            Err(_) => {
                println!("Failed to read input. Try again.");
                continue;
            }
        }
    }
}
