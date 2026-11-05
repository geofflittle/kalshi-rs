use kalshi_rs::markets::models::*;
#[test]

fn test_market_deserialization() {
    let json = r#"{"ticker":"T","event_ticker":"E","market_type":"binary","title":"","subtitle":"","yes_sub_title":"","no_sub_title":"","open_time":"","close_time":"","expected_expiration_time":"","expiration_time":"","latest_expiration_time":"","settlement_timer_seconds":0,"status":"","response_price_units":"","notional_value_dollars":"0.00","yes_bid_dollars":"0.00","yes_ask_dollars":"0.00","no_bid_dollars":"0.00","no_ask_dollars":"0.00","last_price_dollars":"0.00","previous_yes_bid_dollars":"0.00","previous_yes_ask_dollars":"0.00","previous_price_dollars":"0.00","volume_fp":"0.00","volume_24h_fp":"0.00","liquidity_dollars":"0.00","open_interest_fp":"0.00","can_close_early":false,"expiration_value":"","category":"","risk_limit_cents":0,"strike_type":"","tick_size":0,"price_level_structure":"","price_ranges":[]}"#;
    let _: Market = serde_json::from_str(json).unwrap();
}
#[test]

fn test_get_markets_response_deserialization() {
    let json = r#"{"markets":[]}"#;
    let _: GetMarketsResponse = serde_json::from_str(json).unwrap();
}

const LIVE_MARKETS: &str = include_str!("fixtures/get_markets_series.json");
const LIVE_CANDLESTICKS: &str = include_str!("fixtures/get_market_candlesticks.json");
const LIVE_TRADES: &str = include_str!("fixtures/get_trades.json");

#[test]
fn test_live_markets_response_deserialization() {
    let resp: GetMarketsResponse = serde_json::from_str(LIVE_MARKETS).unwrap();
    assert_eq!(resp.markets.len(), 1);
    let market = &resp.markets[0];
    assert_eq!(market.ticker, "KXCANTERRITORY-29");
    assert_eq!(market.open_time, "2025-01-09T18:00:00Z");
    assert_eq!(market.yes_bid_dollars, "0.0740");
    assert_eq!(market.response_price_units, None);
    assert_eq!(market.liquidity_dollars, None);
    assert_eq!(market.tick_size, None);
}

#[test]
fn test_market_without_ticker_is_refused() {
    let mut value: serde_json::Value = serde_json::from_str(LIVE_MARKETS).unwrap();
    value["markets"][0]
        .as_object_mut()
        .unwrap()
        .remove("ticker");
    let err = serde_json::from_value::<GetMarketsResponse>(value).unwrap_err();
    assert!(err.to_string().contains("missing field `ticker`"), "{err}");
}

#[test]
fn test_live_candlesticks_round_trip() {
    let resp: GetMarketCandlesticksResponse = serde_json::from_str(LIVE_CANDLESTICKS).unwrap();
    assert_eq!(resp.candlesticks.len(), 2);
    let written = serde_json::to_string(&resp.candlesticks).unwrap();
    let read: Vec<Candlestick> = serde_json::from_str(&written).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), written);
    let last = &read[1];
    assert_eq!(last.end_period_ts, 1793748120);
    assert_eq!(last.volume_fp, "220.28");
    assert_eq!(last.yes_bid.low_dollars, "0.0440");
    assert_eq!(last.yes_ask.close_dollars, "0.1100");
    assert_eq!(last.price.mean_dollars.as_deref(), Some("0.0982"));
    assert_eq!(read[0].price.close_dollars, None);
}

#[test]
fn test_live_trades_round_trip() {
    let resp: GetTradesResponse = serde_json::from_str(LIVE_TRADES).unwrap();
    assert_eq!(resp.trades.len(), 2);
    let written = serde_json::to_string(&resp.trades).unwrap();
    let read: Vec<Trade> = serde_json::from_str(&written).unwrap();
    assert_eq!(serde_json::to_string(&read).unwrap(), written);
    assert_eq!(read[0].count_fp, "20.28");
    assert_eq!(read[1].yes_price_dollars, "0.0970");
    assert_eq!(read[1].trade_id, "07272f05-98d1-b283-5671-4dafe2774990");
}

#[test]
fn test_live_trades_keep_every_served_field() {
    let served: serde_json::Value = serde_json::from_str(LIVE_TRADES).unwrap();
    let resp: GetTradesResponse = serde_json::from_str(LIVE_TRADES).unwrap();
    assert_eq!(
        serde_json::to_value(&resp.trades).unwrap(),
        served["trades"]
    );
}

#[test]
fn test_trade_display() {
    let resp: GetTradesResponse = serde_json::from_str(LIVE_TRADES).unwrap();
    assert_eq!(
        resp.trades[0].to_string(),
        "Trade: KXCANTERRITORY-29 20.28 @ $0.1100 (yes)"
    );
}

#[test]
fn test_candlestick_display_prints_field_values() {
    let resp: GetMarketCandlesticksResponse = serde_json::from_str(LIVE_CANDLESTICKS).unwrap();
    assert_eq!(resp.to_string(), "candles: 2 for KXCANTERRITORY-29");
    let last = &resp.candlesticks[1];
    let bid = "O/H/L/C=0.0440/0.0740/0.0440/0.0740";
    let ask = "O/H/L/C=0.0970/0.1100/0.0970/0.1100";
    let price = r#"prev=Some("0.0950") o=Some("0.0970") h=Some("0.1100") l=Some("0.0970") c=Some("0.1100")"#;
    assert_eq!(last.yes_bid.to_string(), bid);
    assert_eq!(last.yes_ask.to_string(), ask);
    assert_eq!(last.price.to_string(), price);
    assert_eq!(
        last.to_string(),
        format!(
            r#"ts=1793748120 vol=220.28 oi=Some("37041.48") price[{price}] bid[{bid}] ask[{ask}]"#
        )
    );
}

const LIVE_BATCH_CANDLESTICKS: &str = include_str!("fixtures/batch_get_market_candlesticks.json");

#[test]
fn test_live_batch_candlesticks_deserialization() {
    let resp: BatchCandlesticksResponse = serde_json::from_str(LIVE_BATCH_CANDLESTICKS).unwrap();
    let tickers: Vec<&str> = resp
        .markets
        .iter()
        .map(|m| m.market_ticker.as_str())
        .collect();
    assert_eq!(
        tickers,
        ["KXBTC15M-26SEP010015-15", "KXBTC15M-26SEP010030-30"]
    );
    let first = &resp.markets[0].candlesticks[0];
    assert_eq!(first.end_period_ts, 1788235260);
    assert_eq!(first.volume_fp, "132071.02");
    assert_eq!(first.price.mean_dollars.as_deref(), Some("0.5594"));
    assert_eq!(first.yes_ask.high_dollars, "0.9990");
    let last = &resp.markets[1].candlesticks[1];
    assert_eq!(last.price.close_dollars, None);
    assert_eq!(last.price.previous_dollars.as_deref(), Some("0.9990"));
}

#[test]
fn test_batch_candlesticks_query_encoding() {
    let query = BatchCandlesticksQuery {
        market_tickers: "A,B".to_string(),
        start_ts: 1,
        end_ts: 2,
        period_interval: 1,
    };
    assert_eq!(
        serde_urlencoded::to_string(&query).unwrap(),
        "market_tickers=A%2CB&start_ts=1&end_ts=2&period_interval=1"
    );
}

#[test]
fn test_markets_query_sends_status_filter_as_status() {
    let query = MarketsQuery {
        series_ticker: Some("KXBTC15M".to_string()),
        status: Some("settled".to_string()),
        ..Default::default()
    };
    assert_eq!(
        serde_urlencoded::to_string(&query).unwrap(),
        "series_ticker=KXBTC15M&status=settled"
    );
}
