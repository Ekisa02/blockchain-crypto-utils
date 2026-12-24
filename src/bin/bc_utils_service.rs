use bc_utils::api;
use tokio;

#[tokio::main]
async fn main() -> std::io::Result<()> {
    // Bind to localhost:8080 by default
    println!("Starting blockchain-crypto-utils service at http://127.0.0.1:8080");
    api::run_server("127.0.0.1:8080").await
}
