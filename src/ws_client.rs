use futures_util::{stream, SinkExt, StreamExt};
use tokio::net::TcpStream;
use tokio::sync::Mutex;
use tokio_tungstenite::tungstenite::{http, ClientRequestBuilder};
use tokio_tungstenite::{connect_async, tungstenite::Message};
use tokio_tungstenite::{MaybeTlsStream, WebSocketStream};

use crate::auth::Account;
use crate::errors::KalshiError;
use crate::helpers::create_auth_headers;
use crate::websocket::models::KalshiSocketMessage;

const KALSHI_WS_BASE: &str = "wss://api.elections.kalshi.com";
const WEBSOCKET_PATH: &str = "/trade-api/ws/v2";

pub struct KalshiWebsocketClient {
    sender: Mutex<Option<stream::SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>>>,
    receiver: Mutex<Option<stream::SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>>>,
    cmd_id: std::sync::Mutex<u64>,
    account: Account,
    user_agent: Option<String>,
}

impl KalshiWebsocketClient {
    pub fn new(account: Account) -> Self {
        KalshiWebsocketClient {
            sender: Mutex::new(None),
            receiver: Mutex::new(None),
            cmd_id: std::sync::Mutex::new(1_u64),
            account: account,
            user_agent: None,
        }
    }

    pub fn with_user_agent(mut self, agent: &str) -> Self {
        self.user_agent = Some(agent.to_string());
        self
    }

    pub(crate) fn get_cmd_id(&self) -> u64 {
        // this is the only block that aquires the lock.
        // .lock() only results in an err if user panics while holding lock
        let mut lock = self
            .cmd_id
            .lock()
            .expect("aquiring lock contain cmd_id returned error");
        *lock += 1;
        *lock
    }

    pub(crate) async fn set_sender(
        &self,
        sender: stream::SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, Message>,
    ) {
        let mut lock = self.sender.lock().await;
        *lock = Some(sender);
    }

    pub(crate) async fn set_receiver(
        &self,
        receiver: stream::SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>,
    ) {
        let mut lock = self.receiver.lock().await;
        *lock = Some(receiver);
    }

    pub fn build_promotion_request(&self) -> Result<ClientRequestBuilder, KalshiError> {
        // creating auth headers for auth
        let (key_id, timestamp, signature) =
            create_auth_headers(&self.account, "GET", WEBSOCKET_PATH)?;
        // build request for promotion
        let uri = http::Uri::try_from(format!("{KALSHI_WS_BASE}{WEBSOCKET_PATH}"))
            .map_err(|e| KalshiError::Other(format!("{e}")))?;
        let request = ClientRequestBuilder::new(uri)
            .with_header("KALSHI-ACCESS-KEY", key_id)
            .with_header("KALSHI-ACCESS-TIMESTAMP", timestamp)
            .with_header("KALSHI-ACCESS-SIGNATURE", signature);

        Ok(match &self.user_agent {
            Some(agent) => request.with_header("User-Agent", agent),
            None => request,
        })
    }

    pub async fn connect(&self) -> Result<(), KalshiError> {
        // build request to form a ws connection
        let request = self.build_promotion_request()?;
        // connecting
        let (ws_stream, response) = connect_async(request)
            .await
            .map_err(|e| KalshiError::Other(format!("error forming ws connection: {e}")))?;
        // check response status code
        if let http::StatusCode::SWITCHING_PROTOCOLS = response.status() {
            // if successful, split into sender reciever components and assign fields
            let (sender, receiver) = ws_stream.split();
            self.set_sender(sender).await;
            self.set_receiver(receiver).await;
        } else {
            // if unsuccessful return err and let ws_stream fall out of scope
            let err_string = format!(
                "not switiching protocols, failed with status code: {:?}",
                response.status()
            );
            return Err(err_string.into());
        }
        return Ok(());
    }

    pub async fn send_message(&self, message: String) -> Result<(), KalshiError> {
        let tung_message = Message::text(message);
        let mut lock = self.sender.lock().await;
        // TODO: pattern match this and clean True
        if lock.is_some() {
            return Ok(lock
                .as_mut()
                .unwrap()
                .send(tung_message)
                .await
                .map_err(|_| KalshiError::Other("Failed".into()))?);
        } else {
            return Err(KalshiError::Other(
                "`sender` field is none. call connect method first".into(),
            ));
        }
    }

    pub async fn send_ping(&self, payload: Vec<u8>) -> Result<(), KalshiError> {
        let mut lock = self.sender.lock().await;
        let Some(sender) = lock.as_mut() else {
            return Err(KalshiError::Other(
                "`sender` field is none. call connect method first".into(),
            ));
        };
        sender
            .send(Message::Ping(payload.into()))
            .await
            .map_err(|e| KalshiError::Other(format!("{e}")))
    }

    pub async fn next_unparsed_message(&self) -> Result<Message, KalshiError> {
        // aquire lock
        let mut lock = self.receiver.lock().await;
        let Some(receiver) = lock.as_mut() else {
            return Err(KalshiError::Other(
                "`receiver` field is none. call connect method first".into(),
            ));
        };
        // await next message while holding lock
        let next = receiver.next().await;
        // mapping errs
        match next {
            Some(res) => res.map_err(|e| KalshiError::Other(format!("{e}"))),
            None => Err(KalshiError::Other("Next message resolved to None".into())),
        }
    }

    pub async fn next_message(&self) -> Result<KalshiSocketMessage, KalshiError> {
        let message = self.next_unparsed_message().await?;
        TryInto::<KalshiSocketMessage>::try_into(message)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;
    use tokio_tungstenite::tungstenite::error::ProtocolError;
    use tokio_tungstenite::tungstenite::Error;

    async fn served() -> (KalshiWebsocketClient, JoinHandle<Option<Message>>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let addr = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            let (tcp, _) = listener.accept().await.unwrap();
            let mut ws = tokio_tungstenite::accept_async(tcp).await.unwrap();
            ws.next().await.and_then(Result::ok)
        });
        let (ws, _) = connect_async(format!("ws://{addr}")).await.unwrap();
        let (sender, receiver) = ws.split();
        let client = KalshiWebsocketClient::new(Account::new(String::new(), String::new()));
        client.set_sender(sender).await;
        client.set_receiver(receiver).await;
        (client, server)
    }

    #[tokio::test]
    async fn a_sent_message_reaches_the_server() {
        let (client, server) = served().await;
        client.send_message("hello".into()).await.unwrap();
        assert_eq!(server.await.unwrap(), Some(Message::text("hello")));
    }

    #[tokio::test]
    async fn a_failed_send_reports_the_socket_error() {
        let (client, _server) = served().await;
        let mut sender = client.sender.lock().await;
        sender.as_mut().unwrap().close().await.unwrap();
        drop(sender);
        let socket =
            KalshiError::Other(Error::Protocol(ProtocolError::SendAfterClosing).to_string());
        let message = client.send_message("hello".into()).await.unwrap_err();
        let ping = client.send_ping(Vec::new()).await.unwrap_err();
        assert_eq!(
            (message.to_string(), ping.to_string()),
            (socket.to_string(), socket.to_string())
        );
    }
}
