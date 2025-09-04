use actix_web::{get, App, HttpResponse, HttpServer, Responder};
use serde::Serialize;

#[derive(Serialize)]
struct Message {
    text: String,
}

#[get("/api/message")]
async fn get_message() -> impl Responder {
    let msg = Message {
        text: "Hello from Rust backend!".to_string(),
    };
    HttpResponse::Ok().json(msg)
}

#[actix_web::main]
async fn main() -> std::io::Result<()> {
    println!("\nWebsite running at: http://localhost:8080\n");
    HttpServer::new(|| {
        App::new()
            .service(get_message)
            .service(actix_files::Files::new("/", "frontend").index_file("index.html"))
    })
    .bind(("127.0.0.1", 8080))?
    .run()
    .await
}
