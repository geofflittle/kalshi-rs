use kalshi_rs::markets::models::MarketsQuery;
use kalshi_rs::{Account, KalshiClient};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

async fn served_user_agent(client: impl FnOnce(String) -> KalshiClient) -> Option<String> {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let base = format!("http://{}", listener.local_addr().unwrap());
    let server = tokio::spawn(async move {
        let (mut tcp, _) = listener.accept().await.unwrap();
        let mut head = Vec::new();
        let mut buf = [0u8; 1024];
        while !head.windows(4).any(|w| w == b"\r\n\r\n") {
            let n = tcp.read(&mut buf).await.unwrap();
            if n == 0 {
                break;
            }
            head.extend_from_slice(&buf[..n]);
        }
        let body = r#"{"markets":[]}"#;
        let reply = format!(
            "HTTP/1.1 200 OK\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
            body.len()
        );
        tcp.write_all(reply.as_bytes()).await.unwrap();
        String::from_utf8(head).unwrap()
    });
    client(base)
        .get_all_markets(&MarketsQuery::default())
        .await
        .unwrap();
    let head = server.await.unwrap();
    head.lines().find_map(|line| {
        let (name, value) = line.split_once(':')?;
        name.eq_ignore_ascii_case("user-agent")
            .then(|| value.trim().to_string())
    })
}

#[tokio::test]
async fn test_a_markets_request_sends_the_user_agent_of_the_given_http_client() {
    let account = || Account::new(String::new(), String::new());
    let plain =
        served_user_agent(|base| KalshiClient::new_with_config(account(), Some(base))).await;
    let named = served_user_agent(|base| {
        let http = reqwest::Client::builder()
            .user_agent("kalshi-fun-check")
            .build()
            .unwrap();
        KalshiClient::new_with_config(account(), Some(base)).with_http_client(http)
    })
    .await;
    assert_eq!((plain, named), (None, Some("kalshi-fun-check".to_string())));
}
