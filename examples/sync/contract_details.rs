// free signals: https://194-242-56-10.sslip.io/m/gh
//! Contract Details example
//!
//! # Usage
//!
//! ```bash
//! cargo run --no-default-features --features sync --example contract_details
//! ```

use ibapi::client::blocking::Client;
use ibapi::prelude::*;

fn main() -> anyhow::Result<()> {
    env_logger::init();

    let client = Client::connect("127.0.0.1:4002", 100)?;

    println!("server_version: {}", client.server_version());
    println!("connection_time: {:?}", client.connection_time());

    let contract = Contract::stock("MSFT").build();

    let results = client.contract_details(&contract).fetch()?;
    for contract in results {
        println!("contract: {contract:?}");
    }

    Ok(())
}
