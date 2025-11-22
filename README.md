# Crypto Logger

A tiny, reliable service for fetching crypto prices (with historical bootstrap)
and writing them to per-coin CSV files.

## Overview

Crypto Logger is a lightweight Rust application that periodically fetches
cryptocurrency prices from a configurable data source (currently CoinGecko) and
stores them as CSV time series.

## How it works

### Configuration
```toml
[feeder]
kind = "coingecko"
base_url = "https://api.coingecko.com/api/v3"

[pairs]
coins = ["bitcoin", "ethereum", "solana"]
vs_currency = "usd"

[interval]
seconds = 30

[output]
format = "csv"
path = "data"

[historical]
days = 50
```

### Historical Bootstrap

For each coin:

* If the CSV file does not exist (and `historical` configuration is given):

  * Fetch the last N days of historical prices (market_chart endpoint)
  * Write them chronologically into data/\<coin\>_\<vs_currency\>.csv

#### Real-Time Price Logging

After historical seeding, the logger runs a loop:

* Every interval.seconds
* Fetch current prices for all coins
* Updates the relevant csv file(s)

#### Running the application

```bash
cargo run -- --config config.toml
```
