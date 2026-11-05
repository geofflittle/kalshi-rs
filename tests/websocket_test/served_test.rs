use kalshi_rs::websocket::models::{KalshiSocketMessage, MessageEnvelope};

fn parse(text: &str) -> KalshiSocketMessage {
    KalshiSocketMessage::from_textual_message(text).unwrap()
}

#[test]
fn test_a_served_ticker_parses_as_a_ticker_update() {
    let text = r#"{"type":"ticker","sid":3,"msg":{"market_id":"01a1a337-61db-7672-bf50-7ace0a893c05","market_ticker":"KXBTC15M-26NOV040800-00","price_dollars":"0.9990","yes_bid_dollars":"0.9990","yes_ask_dollars":"1.0000","volume_fp":"5718416.28","open_interest_fp":"1064809.38","dollar_volume":2859208,"dollar_open_interest":532404,"yes_bid_size_fp":"671670.27","yes_ask_size_fp":"0.00","last_trade_size_fp":"0.02","ts":1793797200,"ts_ms":1793797200000,"time":"2026-11-04T13:00:00Z"},"sending_ts_ms":1793797200776}"#;
    match parse(text) {
        KalshiSocketMessage::TickerUpdate(ticker) => {
            assert_eq!(
                (ticker.sid, ticker.msg.market_ticker.as_str(), ticker.msg.ts),
                (3, "KXBTC15M-26NOV040800-00", 1793797200)
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_a_ticker_without_its_market_is_refused() {
    let text = r#"{"type":"ticker","sid":3,"msg":{"price_dollars":"0.9990","yes_bid_dollars":"0.9990","yes_ask_dollars":"1.0000","volume_fp":"1.00","open_interest_fp":"1.00","dollar_volume":1,"dollar_open_interest":1,"ts":1793797200}}"#;
    assert!(KalshiSocketMessage::from_textual_message(text).is_err());
}

#[test]
fn test_a_served_snapshot_parses_with_its_book() {
    let text = r#"{"type":"orderbook_snapshot","sid":1,"seq":1,"msg":{"market_ticker":"KXBTC15M-26NOV040815-15","market_id":"01a1a337-631a-74b6-8e29-4a14933c9280","clock":17344223672,"yes_dollars_fp":[["0.0010","542828.55"],["0.0020","193621.00"]],"no_dollars_fp":[["0.0010","1.00"]]},"sending_ts_ms":1793797953337}"#;
    match parse(text) {
        KalshiSocketMessage::OrderbookSnapshot(snapshot) => {
            assert_eq!(
                snapshot.msg.yes_dollars_fp,
                Some(vec![
                    ("0.0010".to_string(), "542828.55".to_string()),
                    ("0.0020".to_string(), "193621.00".to_string())
                ])
            );
            assert_eq!(snapshot.msg.no_dollars_fp.map(|book| book.len()), Some(1));
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_a_served_empty_snapshot_parses_with_no_book() {
    let text = r#"{"type":"orderbook_snapshot","sid":1,"seq":187686,"msg":{"market_ticker":"KXBTC15M-26NOV040800-00","market_id":"01a1a337-61db-7672-bf50-7ace0a893c05","clock":17343647155},"sending_ts_ms":1793797200857}"#;
    match parse(text) {
        KalshiSocketMessage::OrderbookSnapshot(snapshot) => {
            assert_eq!(
                (snapshot.msg.yes_dollars_fp, snapshot.msg.no_dollars_fp),
                (None, None)
            );
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn test_a_served_delta_and_trade_parse() {
    let delta = r#"{"type":"orderbook_delta","sid":1,"seq":185212,"msg":{"market_ticker":"KXBTC15M-26NOV040815-15","market_id":"01a1a337-631a-74b6-8e29-4a14933c9280","clock":17343628807,"price_dollars":"0.0010","delta_fp":"102315.00","side":"yes","ts":"2026-11-04T13:00:00Z","ts_ms":1793797200000},"sending_ts_ms":1793797200019}"#;
    assert!(matches!(parse(delta), KalshiSocketMessage::OrderbookDelta(d) if d.seq == 185212));
    let trade = r#"{"type":"trade","sid":2,"seq":16944,"msg":{"trade_id":"07273c31-7a81-ba76-4241-8999e39810f4","market_ticker":"KXBTC15M-26NOV040815-15","yes_price_dollars":"0.5000","no_price_dollars":"0.5000","count_fp":"21.00","taker_side":"no","taker_outcome_side":"no","taker_book_side":"ask","is_block_trade":false,"ts":1793797200,"ts_ms":1793797200062},"sending_ts_ms":1793797200101}"#;
    assert!(matches!(parse(trade), KalshiSocketMessage::TradeUpdate(t) if t.seq == 16944));
}

#[test]
fn test_an_error_reply_names_the_command_it_answers() {
    let text = r#"{"id":12,"type":"error","msg":{"code":17,"msg":"Internal error"}}"#;
    let envelope: MessageEnvelope = serde_json::from_str(text).unwrap();
    assert_eq!(envelope.id, Some(12));
    let ticker = r#"{"type":"ticker","sid":3,"msg":{"market_ticker":"T"}}"#;
    let envelope: MessageEnvelope = serde_json::from_str(ticker).unwrap();
    assert_eq!(envelope.id, None);
}
