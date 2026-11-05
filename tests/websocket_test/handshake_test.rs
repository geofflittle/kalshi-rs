use kalshi_rs::{Account, KalshiWebsocketClient};
use rsa::pkcs8::{EncodePrivateKey, LineEnding};
use rsa::RsaPrivateKey;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;

fn throwaway_account() -> Account {
    let key = RsaPrivateKey::new(&mut rand::thread_rng(), 1024).unwrap();
    let pem = key.to_pkcs8_pem(LineEnding::LF).unwrap();
    Account::new(pem.to_string(), "test-key-id".into())
}

fn user_agent(client: &KalshiWebsocketClient) -> Option<String> {
    let request = client
        .build_promotion_request()
        .unwrap()
        .into_client_request()
        .unwrap();
    request
        .headers()
        .get("user-agent")
        .map(|value| value.to_str().unwrap().to_string())
}

#[test]
fn test_a_handshake_sends_no_user_agent_unless_one_is_given() {
    let plain = KalshiWebsocketClient::new(throwaway_account());
    let named = KalshiWebsocketClient::new(throwaway_account()).with_user_agent("kalshi-fun-check");
    assert_eq!(
        (user_agent(&plain), user_agent(&named)),
        (None, Some("kalshi-fun-check".to_string()))
    );
}
