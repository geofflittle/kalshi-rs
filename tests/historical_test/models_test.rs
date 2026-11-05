use kalshi_rs::markets::models::GetTradesResponse;

const LIVE_HISTORICAL_TRADES: &str = include_str!("fixtures/get_historical_trades.json");

#[test]
fn test_live_historical_trades_deserialization() {
    let resp: GetTradesResponse = serde_json::from_str(LIVE_HISTORICAL_TRADES).unwrap();
    assert_eq!(resp.trades.len(), 3);
    assert_eq!(
        resp.cursor.as_deref(),
        Some("EhIKEAch-ROh8b4tCEMBqgaTrpsaDAjciebUBhDQhuGuAg")
    );
    let first = &resp.trades[0];
    assert_eq!(first.trade_id, "0721c323-65b9-941f-ccd4-dcb299a71eef");
    assert_eq!(first.created_time, "2026-09-03T21:33:42.677478Z");
    assert_eq!(first.count_fp, "5.29");
    assert_eq!(first.yes_price_dollars, "0.1300");
    assert!(!first.is_block_trade);
    assert_eq!(first.taker_book_side, "bid");
    assert_eq!(first.taker_outcome_side, "yes");
}

const LIVE_HISTORICAL_MARKETS: &str = include_str!("fixtures/get_historical_markets.json");
const LIVE_HISTORICAL_CANDLESTICKS: &str =
    include_str!("fixtures/get_historical_market_candlesticks.json");

#[test]
fn test_live_historical_markets_deserialization() {
    let resp: kalshi_rs::markets::models::GetMarketsResponse =
        serde_json::from_str(LIVE_HISTORICAL_MARKETS).unwrap();
    assert_eq!(resp.markets.len(), 2);
    assert_eq!(
        resp.cursor.as_deref(),
        Some("CgsI2JTo1AYQ0ODCXhIXS1hCVEMxNU0tMjZTRVAwNDE5MzAtMzA")
    );
    let first = &resp.markets[0];
    assert_eq!(first.ticker, "KXBTC15M-26SEP041945-45");
    assert_eq!(first.close_time, "2026-09-04T23:45:00Z");
    assert_eq!(first.expiration_value, "79694.12");
    assert_eq!(first.floor_strike, Some(79760.63));
    assert_eq!(first.result.as_deref(), Some("no"));
    assert_eq!(resp.markets[1].expiration_value, "79760.63");
}

#[test]
fn test_live_historical_candlesticks_deserialization() {
    use kalshi_rs::historical::models::GetHistoricalMarketCandlesticksResponse;
    let resp: GetHistoricalMarketCandlesticksResponse =
        serde_json::from_str(LIVE_HISTORICAL_CANDLESTICKS).unwrap();
    assert_eq!(resp.ticker, "KXBTC15M-26SEP010015-15");
    assert_eq!(resp.candlesticks.len(), 2);
    let first = &resp.candlesticks[0];
    assert_eq!(first.end_period_ts, 1788235260);
    assert_eq!(first.volume, "132071.02");
    assert_eq!(first.open_interest.as_deref(), Some("84413.06"));
    assert_eq!(first.price.mean.as_deref(), Some("0.5594"));
    assert_eq!(first.price.previous, None);
    assert_eq!(first.yes_ask.high.as_deref(), Some("0.9990"));
    assert_eq!(first.yes_bid.close.as_deref(), Some("0.6500"));
    let last = &resp.candlesticks[1];
    assert_eq!(last.price.close, None);
    assert_eq!(last.price.previous.as_deref(), Some("0.0010"));
}
