//! Models of the historical endpoints, which serve markets settled before the historical cutoff.

use serde::{Deserialize, Serialize};

/// Response from `GET /historical/markets/{ticker}/candlesticks` endpoint.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetHistoricalMarketCandlesticksResponse {
    pub candlesticks: Vec<HistoricalCandlestick>,
    pub ticker: String,
}

/// A candlestick of a market settled before the historical cutoff.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalCandlestick {
    pub end_period_ts: i64,
    pub open_interest: Option<String>,
    pub volume: String,
    pub price: HistoricalPriceStats,
    pub yes_ask: HistoricalSideOhlc,
    pub yes_bid: HistoricalSideOhlc,
}

/// Trade price statistics of a historical candlestick, in dollars, null in a period with no trade.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalPriceStats {
    pub open: Option<String>,
    pub high: Option<String>,
    pub low: Option<String>,
    pub close: Option<String>,
    pub mean: Option<String>,
    pub previous: Option<String>,
}

/// Quote OHLC of one side of a historical candlestick, in dollars.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HistoricalSideOhlc {
    pub open: Option<String>,
    pub high: Option<String>,
    pub low: Option<String>,
    pub close: Option<String>,
}
