fn main() {
    let name = "Faisal";
    let pi = 3.14159;
    let price = 2.5;
    let currency = "JOD";
    let arr = ["JavaScript", "TypeScript", "Rust"];
    println!("hello world from {{{}}}", name);
    println!("{:.2}", pi);
    println!("[{:<7}]", 33);
    println!("[{:>7}]", 33);
    println!("[{:^7}]", 33);
    println!("[{:03}]", 7);
    println!("{} {:.2} {}", "coffee :", price, currency);
    println!("[{:>3}]", 5);
    println!("[{:>3}]", 50);
    println!("[{:>3}]", 500);
    println!("{:?}", arr);
    println!("{:#?}", arr);
}
