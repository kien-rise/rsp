use clap::Parser;
use rsp_primitives::genesis::Genesis;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "genesis-hash")]
#[command(about = "Calculate keccak256 hash of RSP genesis configuration")]
struct Args {
    path: PathBuf,
}

fn main() {
    let args = Args::parse();
    let json = std::fs::read_to_string(&args.path).expect("should be able to read genesis file");
    let chain_config = serde_json::from_str::<alloy_genesis::Genesis>(&json)
        .expect("should be able to parse L1 genesis")
        .config;
    let genesis =
        Genesis::try_from(chain_config.chain_id).unwrap_or_else(|_| Genesis::Custom(chain_config));
    let genesis_bytes =
        bincode::serialize(&genesis).expect("should be able to serialize RSP genesis");
    println!("{:?}", alloy_primitives::keccak256(genesis_bytes));
}
