fn main() {
    println!("Hello, world!");

    // จัดรูปแบบตัวเเลข
    println!("-- Format Numbers --");
    println!("Pi is approximately {:.2}", 3.14159);
    println!("Pi is approximately {value:.2}", value = 3.14159);
    println!("Number padding: {:05}", 42); //เติม 0 หน้าเลขให้ครบ 5 หลัก
    println!("Binary: {:b}, Hex: {:x}, Octal: {:o}", 32, 32, 32); //เลขฐาน 2, 16, 8

    // จัดรูปแบบข้อความ
    println!("-- Format Strings --");
    println!("Left aligned: {:<10}", "Rust"); //จัดชิดซ้าย
    println!("Right aligned: {:>10}", "Rust"); //จัดชิดขวา
    println!("Center aligned: {:^10}", "Rust"); //จัดกลาง

    // การจัดรูปแบบแบบกำหนดเอง
    println!("-- Escape Formatting --");
    println!("Escape sequences: \\n for new line, \\t for tab");
    println!("Backslash: \\\\");
    println!("New line: \nThis is on a new line");
    println!("Tab: \tThis is indented with a tab");
}
