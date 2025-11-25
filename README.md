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

[live]
seconds = 30

[output]
format = "csv"
path = "data"

[historical]
days = 60
```

### Historical Bootstrap

For each coin:

* If the `historical` configuration is given:
  * and the output file is empty (or it doesn't exist):
    * Fetch the last N days of historical prices (market_chart endpoint)
    * Write them chronologically into data/\<coin\>_\<vs_currency\>.csv
  * or, if the output file already contains some data:
    * Fetch the missing entries from the last timestamp until now
    * Write them chronologically into data/\<coin\>_\<vs_currency\>.csv

#### Real-Time Price Logging

After historical seeding, if the `live` configuration is given,
the logger runs a loop:

* Every live.seconds
* Fetch current prices for all coins
* Updates the relevant csv file(s)

#### Running the application

```bash
cargo run -- --config config.toml
```
