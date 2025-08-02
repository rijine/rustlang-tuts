const PI: f64 = 3.14;

fn main() {
    println!("Hello, world!");

    // immutables
    let number = 10;
    println!("number is {number}");

    // Mutables
    let mut mutable_number = 20;
    println!("number is {mutable_number}");
    mutable_number = 31;
    println!("number is {mutable_number}");

    // consts
    const ONE_MINUTE: i32 = 60;
    println!("One minute is : {ONE_MINUTE}s");
    println!("PI is : {PI}");

    // scopes
    let n = 5;
    {
        let n = 6;
        print!("inner scope (n) = {n}")
    }
    println!(", outer scope (n) = {n}");

    // shadowing
    let spaces = "   ";
    let spaces = spaces.len();
    println!("spaces: {spaces}");
}
