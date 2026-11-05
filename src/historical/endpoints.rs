//! Historical module endpoints.
//!
//! This module implements API endpoints for historical operations.

use crate::client::KalshiClient;
use crate::errors::KalshiError;
use crate::historical::models::GetHistoricalMarketCandlesticksResponse;
use crate::markets::models::{
    CandlesticksQuery, GetMarketsResponse, GetTradesQuery, GetTradesResponse, MarketsQuery,
};

const GET_HISTORICAL_TRADES: &str = "/trade-api/v2/historical/trades";
const GET_HISTORICAL_MARKETS: &str = "/trade-api/v2/historical/markets";
const GET_HISTORICAL_MARKET_CANDLESTICKS: &str = "/trade-api/v2/historical/markets/{}/candlesticks";

impl KalshiClient {
    /// Retrieves trades served by the historical endpoint.
    ///
    /// **Endpoint:** `GET /historical/trades`
    ///
    /// # Query Parameters
    /// - `limit` - Maximum number of trades to return
    /// - `cursor` - Pagination cursor for additional results
    /// - `ticker` - Filter trades for a specific market ticker
    /// - `min_ts` - Filter trades after this timestamp
    /// - `max_ts` - Filter trades before this timestamp
    ///
    /// # Returns
    /// [`GetTradesResponse`] containing a vector of Trade objects
    ///
    /// # Models Used
    /// - Query: [`GetTradesQuery`]
    /// - Response: [`GetTradesResponse`]
    pub async fn get_historical_trades(
        &self,
        limit: Option<u16>,
        cursor: Option<String>,
        ticker: Option<String>,
        min_ts: Option<u64>,
        max_ts: Option<u64>,
    ) -> Result<GetTradesResponse, KalshiError> {
        let params = GetTradesQuery {
            limit,
            cursor,
            ticker,
            min_ts,
            max_ts,
        };
        self.get_query_at(GET_HISTORICAL_TRADES, &params).await
    }

    /// Retrieves markets settled before the historical cutoff.
    ///
    /// **Endpoint:** `GET /historical/markets`
    ///
    /// # Models Used
    /// - Query: [`MarketsQuery`]
    /// - Response: [`GetMarketsResponse`]
    pub async fn get_historical_markets(
        &self,
        params: &MarketsQuery,
    ) -> Result<GetMarketsResponse, KalshiError> {
        self.get_query_at(GET_HISTORICAL_MARKETS, params).await
    }

    /// Retrieves candlesticks of a market settled before the historical cutoff.
    ///
    /// **Endpoint:** `GET /historical/markets/{ticker}/candlesticks`
    ///
    /// # Models Used
    /// - Query: [`CandlesticksQuery`]
    /// - Response: [`GetHistoricalMarketCandlesticksResponse`]
    pub async fn get_historical_market_candlesticks(
        &self,
        ticker: &str,
        start_ts: i64,
        end_ts: i64,
        period_interval: u32,
    ) -> Result<GetHistoricalMarketCandlesticksResponse, KalshiError> {
        let path = GET_HISTORICAL_MARKET_CANDLESTICKS.replacen("{}", ticker, 1);
        let params = CandlesticksQuery {
            start_ts,
            end_ts,
            period_interval,
        };
        self.get_query_at(&path, &params).await
    }
}
