fn main() {
    println!("--------------- Type Variables ---------------");

    // statically typed และการอนุมค่าตัวแปร
    println!("Rust is a statically typed language, meaning types are checked at compile time.");
    let a: i32 = 10; // กำหนดชนิดตัวแปรเป็น i32
    let b = 20; // Rust จะอนุมค่าชนิดตัวแปรเป็น i32 โดยอัตโนมัติ

    println!("integer with explicit type: {}", a);
    println!("integer with inferred type: {}", b);

    //scelar type: float-point
    println!("--------------- Scalar Types ---------------");
    let temp = 36.6; // Rust จะอนุมค่าชนิดตัวแปรเป็น f64 โดยอัตโนมัติ มีจำนวนทศนิยม 15-17
    let pressure: f32 = 36.6; // กำหนดชนิดตัวแปรเป็น f32 มีจำนวนทศนิยม 6-9

    println!("Temperature in f64: {}", temp);
    println!("Temperature in f32: {}", pressure);

    println!("--------------- Signed Types ---------------");
    // signed types: i8, i16, i32, i64, i128, isize
    let negative_number: i32 = -42; // signed 32-bit integer
    let small_number: i8 = 127; // signed 8-bit integer
    let max_isize: isize = std::isize::MAX; // maximum value for isize
    println!("Negative number (i32): {}", negative_number);
    println!("Small number (i8): {}", small_number);
    println!("Maximum isize: {}", max_isize);

    println!("--------------- Unsigned Types ---------------");
    // unsigned types: u8, u16, u32, u64, u128, usize
    let positive_number: u32 = 42; // unsigned 32-bit integer
    let large_number: u64 = 1_000_000_000; // unsigned 64-bit integer   
    let max_usize: usize = std::usize::MAX; // maximum value for usize
    println!("Positive number (u32): {}", positive_number);
    println!("Large number (u64): {}", large_number);
    println!("Maximum usize: {}", max_usize);

    println!("--------------- Boolean Type ---------------");
    // boolean type: bool
    let is_active: bool = true; // true or false
    println!("Is active: {}", is_active);

    println!("--------------- Character Type ---------------");
    // character type: char
    let letter: char = 'R'; // single Unicode character
    let emoji: char = '😊'; // Unicode emoji characte
    println!("Letter: {}, Emoji: {}", letter, emoji); // print the letter

    println!("--------------- String Type ---------------");
    let greeting: String = "Hello, Rust!".to_string(); // convert string literal to String type
    println!("Greeting: {}", greeting); // print the string

    // ตัวแปร variable
    println!("--------------- Variables ---------------");
    let mut count = 0; // mutable variable
    count += 1; // increment count
    println!("Count after increment: {}", count);

    // การจัดรูปแบบข้อความ
    println!("--------------- Interpolation ---------------");
    let name = "Rust";
    let version = 1.65;
    println!("Welcome to {}, version {}", name, version); // string interpolation

    println!("--------------- Mutability การเปลี่ยนแปลงค่าได้ และ ไม่ได้ ---------------");
    // การเปลี่ยนแปลงค่าได้ (mutable) และ ไม่ได้ (immutable)
    let mut mutable_var = 10; // mutable variable
    mutable_var = 20; // mutable variable can be changed

    let immutable_var = 30; // immutable variable
    // immutable_var = 40; // error: cannot change immutable variable
    println!(
        "Mutable variable: {}, Immutable variable: {}",
        mutable_var, immutable_var
    );

    println!("--------------- Constants ---------------");
    // การประกาศค่าคงที่ (constant) และการใช้ค่าคงที่
    // ต้องกำหนดชนิดตัวแปรให้ชัดเจน (type_annotation) และไม่สามารถเปลี่ยนแปลงค่าได้
    const MAX_POINTS: u32 = 100_000; // constant value
    const MIN_POINTS: u32 = 0; // constant value
    println!("Maximum points: {}", MAX_POINTS);
    println!("Minimum points: {}", MIN_POINTS);

    //ค่าคงที่ไม่สามารถเปลี่ยนแปลงได้
    // MAX_POINTS = 200_000; // error: cannot assign twice to immutable constant

    println!("--------------- Variable shadowing ---------------");
    // การทำ shadowing ตัวแปร
    // การทำ shadowing สามารถเปลี่ยนชนิดตัวแปรได้
    let shadowed_var = 5; // original variable
    println!("Original variable: {}", shadowed_var);
    // การประกาศตัวแปรใหม่ที่มีชื่อเดียวกันจะทำให้ตัวแปรเดิมถูกซ่อน (shadowed)
    let shadowed_var = "Shadowed"; // shadowed variable
    println!("Shadowed variable: {}", shadowed_var);

    println!("--------------- Scopes and Blocks ---------------");

    // การใช้สโคป (scope) และบล็อก (block)
    let outer_var = 10; // outer variable
    {
        let inner_var = 20; // inner variable
        println!(
            "Inner variable: {}, Outer variable: {}",
            inner_var, outer_var
        );
        // inner_var can access outer_var
    }
    // inner_var cannot access outer_var

    println!("Use types alias");
    // การใช้ type alias เพื่อสร้างชื่อใหม่ให้กับชนิดตัวแปร

    #[allow(unused_variables)]
    let distance: Kilometers = 100; // using type alias 
    #[allow(unused_variables)]
    let height: Meters = 1.75; // using type alias

    println!("--------------- Error Handling ---------------");
    // จัดการข้อผิดพลาด (Error Handling)
    match divide(10.0, 0.0) {
        Ok(result) => println!("Division result: {}", result),
        Err(e) => println!("Error: {}", e),
    }
}

/* Errors codes
 */
fn divide(numerator: f64, denominator: f64) -> Result<f64, &'static str> {
    if denominator == 0.0 {
        Err("Cannot divide by zero")
    } else {
        Ok(numerator / denominator)
    }
}
// Type alias for a type
// Type alias ช่วยให้โค้ดอ่านง่ายขึ้นและสามารถใช้แทนชนิดตัวแปรที่ซับซ้อนได้
type Meters = f64; // type alias for f64
type Kilometers = i32; // type alias for i32

// Compiler directives like allow and deny
#[allow(dead_code)]
#[allow(unused_variables)]
fn unused_function() {
    let unused_variable = 42; // This variable is not used, but the code compiles due to the allow directive
    println!("This function demonstrates unused variables.");
}
