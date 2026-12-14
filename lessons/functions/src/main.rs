fn greet(name: &str, age: u32) {
    println!("Hello {}!", name);
    println!("i am {} years old", age);
}

fn double(x: i32) -> i32 {
    x * 2
}

fn is_adult(age: u32) -> bool {
    age >= 18
}

fn describe_age(age: u32) -> &'static str {
    if age < 13 {
        "You are a child"
    } else if age < 18 {
        "You are a teenager"
    } else {
        "You are an adult"
    }
}

fn main() {
    let name = "Faisal";
    let age = 23;

    greet(name, age);

    let result = double(10);
    println!("double of {} is {}", 10, result);

    let adult = is_adult(age);
    println!("{} is an adult? {}", name, adult);

    println!("{} -> {}", age, describe_age(age));
    println!("{} -> {}", 5, describe_age(5));
    println!("{} -> {}", 15, describe_age(15));
}
