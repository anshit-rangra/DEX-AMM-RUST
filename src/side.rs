use actix_web::{get, post, web, App, HttpResponse, HttpServer, Responder};
use serde::{Deserialize, Serialize};

// ==========================================
// 1. Define Data Models
// ==========================================

// Struct for INCOMING data (Request Body)
// We derive 'Deserialize' so serde can transform JSON into this struct.
#[derive(Deserialize)]
struct UserRequest {
    username: String,
    age: u8,
}

// Struct for OUTGOING data (Response Body)
// We derive 'Serialize' so serde can transform this struct into JSON.
#[derive(Serialize)]
struct UserResponse {
    message: String,
    status: String,
}

// ==========================================
// 2. Define Handlers
// ==========================================

// Handler for POST /users
// Actix automatically attempts to parse the body into 'info'.
// If parsing fails (e.g., missing field), it returns 400 Bad Request automatically.
#[post("/users")]
async fn create_user(info: web::Json<UserRequest>) -> impl Responder {
    

    // Business logic simulation
    let response_message = if info.age >= 18 {
        format!("Welcome, {}! Your account is created.", info.username)
    } else {
        format!("Sorry {}, you must be 18 or older.", info.username)
    };

    // Construct the response object
    let response_obj = UserResponse {
        message: response_message,
        status: "success".to_string(),
    };

    // Return the struct wrapped in web::Json
    // This sets the "Content-Type: application/json" header automatically
    web::Json(response_obj)
}

// A simple health check handler
#[get("/health")]
async fn health_check() -> impl Responder {
    HttpResponse::Ok().body("Server is running")
}

// ==========================================
// 3. Main Function
// ==========================================
#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("Server starting at http://127.0.0.1:3000");

    HttpServer::new(|| {
        App::new()
            // Register our handlers
            .service(create_user)
            .service(health_check)
    })
    .bind(("127.0.0.1", 3000))?
    .run()
    .await
}