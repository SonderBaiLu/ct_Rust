use axum::body::Body;
use axum::http::Request;
use axum::Router;
use axum::routing::get;
#[tokio::main]
async fn main() {
    let app = Router::new()
        .route("/", get((request)));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:3001").await.unwrap();
    axum::serve(listener,app).await.unwrap();
}

async fn request(request: Request<Body>) -> String {
    dbg!(&request);
    dbg!(request.uri().path());
    dbg!(request.headers().get("X-Test-Header"));
    dbg!(request.headers().get("X-Test-Body"));
    format!("Hello, {}!", request.uri().path())
}