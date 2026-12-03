use axum::{Router, extract::Path, routing::get};

// path 提取器
//
#[tokio::main]
async fn main() {
    let app =  Router::new()
        .route("/{name}",get(name))
        .route("/{name}/{age}", get(get_c));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:4000").await.unwrap();
    axum::serve(listener, app).await.unwrap();
}

async fn name(Path(name): Path<String>) -> String {
    format!("姓名:{}", name)
}
async fn get_c(Path((name,age)):Path<(String,i32)>) -> String{
    format!("姓名：{} - 年龄：{}", name, age)
}
