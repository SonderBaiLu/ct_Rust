use axum::{Form, Router};
use axum::routing::get;
use serde::Deserialize;
use tokio::net::TcpListener;

#[derive(Debug, Deserialize)]
struct Person {
    name: String,
    age: u32,
    email: String,
    password: String,

}
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get(accept_from));
    let listener  = TcpListener::bind("127.0.0.1:3000").await.unwrap();
    axum::serve(listener,app).await.unwrap();
}

async fn accept_from(Form(login): Form<Person>) -> String{
    dbg!(&login);
    "登录成功".to_string()
}