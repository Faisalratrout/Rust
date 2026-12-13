fn main() {
    let name = "Faisal";
    let pi = 3.14159;
    let price = 2.5;
    let currency = "JOD";
    let x = "coffee :";
    println!("hello world from {{{}}} ", name);
    println!("{:.2}", pi );
    println!("[{:<7}]",33);
    println!("[{:>7}]",33);
    println!("[{:^7}]",33);
    println!("[{:<03}]",7);
    println!("{} {:.2} {}", x,  price , currency); 
    
}
