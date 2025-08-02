fn main() {
    //
    let input = "100";
    let converted: u32 = input.parse().expect("Not parsable");

    println!("Converted = {}", converted + 10);

    // other types
    let num: i8 = 10;
    let pi: f32 = 3.1415;
    let is_allowed: bool = true;
    let ch: char = 'A';

    // compound types
    let cord: (f32, f32) = (1.5, 12.3); // tuple
    let people: [&str; 3] = ["apple", "orange", "grapes"]; // arrays

    // integers
    let ni = 100;
    println!("max int: {}", i32::MAX);
    println!("max unsigned: {}", u32::MAX);
    let isize = 100;
    println!("max isize: {}", isize::MAX);
    println!("max isize: {}", i64::MAX);
    println!("min u8: {}", u8::MIN);
    println!("max u8: {}", u8::MAX);
    println!("min i8: {}", i8::MIN);
    println!("max i8: {}", i8::MAX);

    //overflows
    let t1: i8 = 100;
    let t2: i8 = 100;
    // print!("sum ={} ", t1 + t2);

    // formats
    let i1: i32 = 1_000_000;
    println!("1 Million: {}", i1);

    // Floats
    let f1: f32 = 100.141121212;
    let f2: f64 = 100.123456789012345678;

    println!("Float 32 {}", f1);
    println!("Float 64 {}", f2);

    let f3: f64 = 0.1;
    let f4: f64 = 0.2;
    let f5: f64 = f3 + f4;
    println!("Float sums: {}", f5);
    println!("Float Sum equalty: {}", f5 == 0.3);

    // booleans
    let bool1 = false;

    // advanced compunds datatypes
    let tup1 = (1, 3.5, false);
    let tup2: (u8, f32, bool) = (1, 3.5, false);
    let tup3: (u8, f32, bool) = (1, 3.2, false);
    println!("tuple = {:?}", tup1);
    println!("tuple = {:?}", tup2);
    println!("tuple equality = {}", tup1 == tup2);
    println!("tuple equality = {}", tup1 == tup3);

    let (tx, ty, tz) = tup3;
    println!("tuple = {} {} {}", tx, ty, tz);
    println!("tuple = {} {} {}", tup1.0, tup1.1, tup1.2);

    // units
    let empty_tuple: () = ();

    // arrays
    let numbers: [u8; 3] = [1, 2, 3];
    println!("arrays = {:?}", numbers);
}
