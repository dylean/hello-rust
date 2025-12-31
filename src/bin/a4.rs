fn main() {
    let my_name = "John";
    match my_name {
        "John" => println!("Hello, John!"),
        "Jane" => println!("Hello, Jane!"),
        _ => println!("Hello, {}!", my_name),
    }
}