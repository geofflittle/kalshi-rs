use kalshi_rs::websocket::models::{EnvelopeBody, MessageEnvelope, MessageKind};

fn envelope(text: &str) -> MessageEnvelope {
    serde_json::from_str(text).unwrap()
}

#[test]
fn test_envelope_reads_a_served_delta() {
    let text = r#"{"type":"orderbook_delta","sid":1,"seq":2853568,"msg":{"market_ticker":"KXBTC15M-26NOV040730-30","market_id":"01a1a337-5e51-72ba-bf5d-c750014d9fae","clock":17333207044,"price_dollars":"0.3900","delta_fp":"-1.00","side":"yes","ts":"2026-11-04T12:27:36.171Z","ts_ms":1793795256171},"sending_ts_ms":1793795256176}"#;
    assert_eq!(
        envelope(text),
        MessageEnvelope {
            kind: MessageKind::OrderbookDelta,
            id: None,
            sid: Some(1),
            seq: Some(2853568),
            msg: Some(EnvelopeBody {
                market_ticker: Some("KXBTC15M-26NOV040730-30".into())
            }),
        }
    );
}

#[test]
fn test_envelope_reads_a_served_ticker_without_seq() {
    let text = r#"{"type":"ticker","sid":3,"msg":{"market_id":"01a1a337-3f5a-7990-9a84-8834050b17ae","market_ticker":"KXBTC15M-26NOV040200-00","price_dollars":"0.9990","yes_bid_dollars":"0.9990","yes_ask_dollars":"1.0000","volume_fp":"6423175.94","open_interest_fp":"2970456.18","dollar_volume":3211587,"dollar_open_interest":1485228,"yes_bid_size_fp":"581118.12","yes_ask_size_fp":"0.00","last_trade_size_fp":"174.03","ts":1793775600,"ts_ms":1793775600000,"time":"2026-11-04T07:00:00Z"},"sending_ts_ms":1793775600499}"#;
    let read = envelope(text);
    assert_eq!(
        (read.kind, read.sid, read.seq),
        (MessageKind::Ticker, Some(3), None)
    );
}

#[test]
fn test_envelope_reads_a_served_ok_with_seq_and_no_market() {
    let text = r#"{"type":"ok","id":26,"sid":1,"seq":2853567,"msg":{"market_tickers":["KXBTC15M-26NOV040730-30","KXBTC15M-26NOV040745-45"]},"sending_ts_ms":1793795256176}"#;
    assert_eq!(
        envelope(text),
        MessageEnvelope {
            kind: MessageKind::Ok,
            id: Some(26),
            sid: Some(1),
            seq: Some(2853567),
            msg: Some(EnvelopeBody {
                market_ticker: None
            }),
        }
    );
}

#[test]
fn test_envelope_reads_a_type_the_client_does_not_name() {
    let read = envelope(r#"{"type":"order_group_updates","sid":9,"seq":4,"msg":{}}"#);
    assert_eq!(
        (read.kind, read.sid, read.seq),
        (MessageKind::Other, Some(9), Some(4))
    );
}
