use std::env;

const DEFAULT_NAME: &str = "world";

fn main() {
    let mut args = env::args().skip(1);
    let first_arg = args.next();

    if matches!(first_arg.as_deref(), Some("-h" | "--help")) {
        print_help();
        return;
    }

    let name = first_arg.as_deref().unwrap_or(DEFAULT_NAME);
    println!("{}", greeting_for(name));
}

fn greeting_for(name: &str) -> String {
    format!("Hello, {name}!")
}

fn print_help() {
    println!("Usage: hello_world [NAME]");
    println!();
    println!("Prints a friendly greeting. If NAME is omitted, greets the world.");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn greets_the_default_name() {
        assert_eq!(greeting_for(DEFAULT_NAME), "Hello, world!");
    }

    #[test]
    fn greets_a_provided_name() {
        assert_eq!(greeting_for("Rust"), "Hello, Rust!");
    }
}
