use std::net::TcpListener;

use zero2prod::run;

#[tokio::test]
async fn test_health_check() {
    let app_url = spawn_app();
    let response = reqwest::get(app_url).await.unwrap();
    assert_eq!(response.status(), 200);
}

fn spawn_app() -> String {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let address = listener.local_addr().unwrap();
    let ip = address.ip().to_string();
    let port = address.port();
    let server = run(listener).expect("Failed to start server");
    tokio::spawn(server);
    format!("http://{ip}:{port}")
}
