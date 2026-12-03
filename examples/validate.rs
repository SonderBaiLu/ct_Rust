
use axum::{Json, Router, routing::{get, post}};
use serde::Deserialize;
use validator::{Validate, ValidationError};


#[derive(Debug, Deserialize, Validate)]
struct User{
    #[validate(custom(function = v_name))]
    name: String,
    #[validate(range(min = 6, max = 20, message = "请输入正确的密码"))]
    age: u8
}

fn v_name(username: &str) -> Result<(), ValidationError>{
    dbg!(username);
    if username == "admin" {
        return Err(ValidationError::new("参数错误"))
    }
    Ok(())
}

async fn hello(Json(data): Json<User>)-> String{
    if let Err(e) = data.validate(){
        return format!("msg {}",e);
    }
    format!("hello successfully")
}

#[tokio::main]
async fn main(){
    let app = Router::new()
        .route("/va", post(hello));
    let line = tokio::net::TcpListener::bind("127.0.0.1:5509").await.unwrap();
    axum::serve(line, app).await.unwrap();
}
