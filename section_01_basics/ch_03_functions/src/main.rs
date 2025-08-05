fn main() {
    println!("message from main.rs");
    print_message();

    // เรียกใช้ฟังก์ชันที่มีพารามิเตอร์
    greet("Alice");

    // เรียกใช้ฟังก์ชันที่มีการคืนค่า
    let subtract_result = subtract(10, 5);
    println!("The result of subtraction is: {}", subtract_result);

    // เรียกใช้ฟังก์ชันที่คืนค่าโดยไม่ใช้คำสั่ง return
    let multiply_result = multiply(4, 5);
    println!("The product is: {}", multiply_result);

    //การประเมินค่าของบล็อค Block evaluations
    let y = {
        let x = 3;
        x + 5 // บล็อคนี้จะคืนค่า 8 (ไม่มี semicolon)     
    };
    println!("The value of y is: {}", y);
}

// การนิยามฟังก์ชัน (Function Definition)
// fn และตั้งชื่อแบบ snake_case
fn print_message() {
    println!("message from print_message function");
}

// การนิยามฟังก์ชันที่มีพารามิเตอร์
// การนิยามฟังก์ชันที่มีพารามิเตอร์
fn greet(name: &str) {
    println!("Hello, {}!", name);
}

//function return type
fn subtract(x: i32, y: i32) -> i32 {
    return x - y;
}

//function implicitly return value
fn multiply(x: i32, y: i32) -> i32 {
    x * y
}
