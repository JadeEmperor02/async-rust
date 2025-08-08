#[tokio::main]
async fn main() {
    let awaited_value: Vec<String> = return_something().await;
    println!("awaited value is {:?}", awaited_value);
}

async fn say_something() -> String {
    String::from("i'm an async function")
}

async fn return_something() -> Vec<String> {
    let mut returned_vec: Vec<String> = Vec::new();
    let value: String = say_something().await;
    returned_vec.push(value);
    returned_vec.push("jade was here".to_string());
    returned_vec
}
