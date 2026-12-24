#[cfg(test)]
mod integration {
    use reqwest::Client;
    use tokio;

    #[tokio::test]
    async fn test_ping() {
        // Start server in background task
        tokio::spawn(async {
            let _ = bc_utils::api::run_server("127.0.0.1:18080").await;
        });
        // Give server a short moment
        tokio::time::sleep(std::time::Duration::from_millis(200)).await;
        let c = Client::new();
        let res = c.get("http://127.0.0.1:18080/v1/ping").send().await.unwrap();
        assert!(res.status().is_success());
        let body = res.text().await.unwrap();
        assert_eq!(body, "pong");
    }
}
