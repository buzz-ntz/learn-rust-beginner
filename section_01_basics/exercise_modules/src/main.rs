mod config;
mod models;
mod services;

fn main() {
    println!("Hello, world!");
    config::init();
    models::user::show_user();
    models::product::product();
    services::auth::register();
    services::auth::login();
    services::auth::logout();
    services::payment::process_payment(100.0);
    // You can call other functions from the modules as needed
}

// This is the main entry point for the Rust application.// It initializes the application and can be extended to include module imports and function calls.
// Additional setup code can go here
