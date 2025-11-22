use anyhow::Result;
use clap::Parser;
use std::path::PathBuf;

use crypto_logger::{config::Config, logger::Logger};

#[derive(Debug, Parser)]
struct Args {
    /// config-file path
    #[arg(long)]
    config: PathBuf,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let config = Config::load(args.config)?;
    println!("{:?}", config);
    let logger = Logger::from_config(config)?;
    logger.run().await?;
    Ok(())
}
