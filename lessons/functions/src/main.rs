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
    } else if age >= 13 && age < 18 {
        "You are a teenager"
    } else {
        "You are an adult"
    }
}

fn main() {
    let name = "Faisal";
    greet(name, 23);
    let result = double(10);
    println!("double of {} is {}", 10, result);
    let adult = is_adult(23);
    println!("{} is an adult ? {}", name, adult);
    println!("describe age of {}", name);
    let description = describe_age(23);
    println!("{}", description);
    // describe_age(23);
}
