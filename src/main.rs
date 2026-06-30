fn main() {
    let number = 15;
    let string = rainbow(number);

    println!("{}", string);
}

fn rainbow(input: u32) -> String {
    let mut result = String::new();

    if input.is_multiple_of(3) {
        result.push_str("Ping");
    }

    if input.is_multiple_of(5) {
        result.push_str("Pong");
    }

    if result.is_empty() {
        return input.to_string();
    }
    result
}
