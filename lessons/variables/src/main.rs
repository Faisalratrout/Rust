fn main() {
    let name = "Faisal";
    let age = 23;
    println!("Hello, {}! i am {} years old", name, age);
    let age = age + 1;

    // println!("Hello, {}! i am {} years old", name, age);
    println!("i am {} years old now ", age);
    let score = 10;
    println!("{}", score);
    let score = "ten";
    println!("{}", score);
    let _x: u32 = 32;
    // let  mut x : i32 = 32;
    // let  mut x : u8 = 32;
    let x: f64 = 32.0;
    let boolean = true;
    let character = 'F';
    // let age : u8 =  -55 ;
    let letter: char = 'F';
    // let big : u8 = 300 ;
    println!(
        "
   x:{}
   boolean:{}
   character:{}
   age:{}
   letter:{} ",
        x, boolean, character, age, letter
    );
    let person = ("Faisal", 23, true);
    // let ( name , age , active )= person ;
    println!("name:{} , age:{} , active:{}", person.0, person.1, person.2);
    let arr = [1, 2, 3, 4, 5];
    println!(" {} {} {}", arr[0], arr[arr.len() - 1], arr.len());
    let zeros = [0; 4];
    println!(" {:?}", zeros);
    // let mixed = [1, "two", 3];
    // println!("{}", arr[10]);
    // println!("{}", person.5);
}
