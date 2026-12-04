mod feature;

use std::{env, net::SocketAddr, path::PathBuf, sync::Arc};
use tokio::sync::Mutex;
use tower_http::cors::CorsLayer;
use feature::todo::{endpoint, infrastructure::{JsonTodoCommandRepository, JsonTodoQueryRepository}};

#[tokio::main]
async fn main() {
    let address: SocketAddr = env::var("TODO_API_ADDR")
        .unwrap_or_else(|_| "127.0.0.1:3001".to_owned())
        .parse()
        .expect("TODO_API_ADDR must be a valid socket address");
    let db_path = env::var_os("TODO_DB_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("api/data/todos.json"));
    let lock = Arc::new(Mutex::new(()));
    let queries = Arc::new(JsonTodoQueryRepository::new(db_path.clone(), lock.clone()));
    let commands = Arc::new(JsonTodoCommandRepository::new(db_path, lock));
    let app = endpoint::router(queries, commands).layer(CorsLayer::permissive());

    let listener = tokio::net::TcpListener::bind(address).await.expect("bind API address");
    println!("Todo API listening at http://{address}");
    axum::serve(listener, app).await.expect("serve API");
}
