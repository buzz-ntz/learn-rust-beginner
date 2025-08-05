mod greetings;
mod meeting;

// use greetings::evening;
// use greetings::morning;

// use greetings::{evening, morning};

use greetings::evening::*;
use greetings::morning::*;

fn main() {
    println!("message from main.rs file in ch_04_modules");
    // เรียกใช้ฟังก์ชันที่อยู่ในโมดูล
    meeting::hello();

    // greetings::morning::good_morning();
    // greetings::evening::good_evening();
    // morning::good_morning();
    // evening::good_evening();
    good_morning();
    good_evening();
}
