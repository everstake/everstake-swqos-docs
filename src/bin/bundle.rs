//! Minimal working example: send an atomic bundle to Everstake Landing.
//!
//! A bundle is up to 5 signed transactions that land together, in the given order, in one
//! block, or not at all. Bundles go to the Jito-compatible `sendBundle` method on the
//! `/api/v1/bundles` path of a Landing RPC endpoint, not to the RPC root.
//!
//! Run:
//!   EVERSTAKE_BUNDLE_KEY=<your bundle key> cargo run --bin bundle
//! Optional: KEYPAIR=/path/to/keypair.json (default: ~/.config/solana/id.json)
use {
    anyhow::{Context, Result, anyhow, bail},
    serde_json::{Value, json},
    solana_client::{nonblocking::rpc_client::RpcClient, rpc_config::CommitmentConfig},
    solana_sdk::{
        instruction::Instruction,
        pubkey,
        pubkey::Pubkey,
        signature::{Signature, Signer, read_keypair_file},
        transaction::Transaction,
    },
    solana_system_interface::instruction,
    std::{
        fmt,
        time::{Duration, Instant},
    },
};

// TODO: use the RESOURCES.md RPC endpoint closest to you, with the `/api/v1/bundles` path.
const BUNDLE_URL: &str = "http://fra-swqos.everstake.com/api/v1/bundles";
/// Reads chain state only (blockhash, signature statuses). Use your own RPC in production.
const SOLANA_RPC_URL: &str = "https://api.mainnet-beta.solana.com";
/// Header carrying the bundle key Everstake issued to you.
const BUNDLE_AUTH_HEADER: &str = "x-bundle-auth";
/// The minimum tip (RESOURCES.md -> Min Lamports), in one transfer. The tip is forwarded
/// to the block-engine auction: a higher tip improves the bundle's position there.
const TIP_LAMPORTS: u64 = 1_000_000;
/// Block engines take legacy / v0 transactions up to the packet size.
const MAX_BUNDLE_TX_SIZE: usize = 1232;
/// `sendBundle` error: the next leader cannot take a bundle right now. Worth a retry:
/// leaders rotate every 4 slots (~1.6 s).
const NO_RELAY_AVAILABLE: i64 = -32001;
const MAX_ATTEMPTS: u32 = 8;
const RETRY_DELAY: Duration = Duration::from_millis(500);
/// About as long as a blockhash stays valid.
const LANDING_TIMEOUT: Duration = Duration::from_secs(60);

#[tokio::main]
async fn main() -> Result<()> {
    let bundle_key = std::env::var("EVERSTAKE_BUNDLE_KEY")
        .context("set EVERSTAKE_BUNDLE_KEY to the bundle key Everstake issued to you")?;
    let keypair_path = std::env::var("KEYPAIR").unwrap_or_else(|_| {
        let home = std::env::var("HOME").unwrap_or_default();
        format!("{home}/.config/solana/id.json")
    });
    let payer = read_keypair_file(&keypair_path)
        .map_err(|e| anyhow!("failed to read keypair {keypair_path}: {e}"))?;

    // Same HTTP/2 setup as `rpc.rs`: h2c on http:// (for https:// drop
    // `http2_prior_knowledge`, HTTP/2 is negotiated via ALPN). Reuse one client: the
    // connection stays open between bundles.
    let landing = BundleClient {
        http: reqwest::Client::builder()
            .http2_prior_knowledge()
            .timeout(Duration::from_secs(10))
            .pool_idle_timeout(Duration::from_secs(30))
            .build()?,
        url: BUNDLE_URL,
        key: bundle_key,
    };
    let solana_client =
        RpcClient::new_with_commitment(SOLANA_RPC_URL.to_owned(), CommitmentConfig::confirmed());

    // 1. Tip accounts: the same list as RESOURCES.md. Fetch once and cache it.
    let tip_accounts: Vec<Pubkey> = landing
        .call("getTipAccounts", json!([]))
        .await??
        .as_array()
        .context("getTipAccounts: expected an array")?
        .iter()
        .filter_map(|v| v.as_str()?.parse().ok())
        .collect();
    if tip_accounts.is_empty() {
        bail!("getTipAccounts returned no tip accounts");
    }

    // Every transaction of a bundle uses a recent blockhash; bundles expire with it.
    let blockhash = solana_client.get_latest_blockhash().await?;

    // Pick a tip account at random for every bundle: each one is write-locked by the
    // transactions paying it, so spreading the load avoids contention. (A byte of the
    // blockhash serves as the random number here, to spare a `rand` dependency.)
    let tip_account = tip_accounts[usize::from(blockhash.to_bytes()[0]) % tip_accounts.len()];
    println!("Tip account: {tip_account}");

    // 2. Your transactions: normal, fully signed transactions. Replace these instructions
    //    with your own. Use at most 4 transactions: on block-engine routes Everstake appends
    //    one more (the tip forward), and 5 is the limit.
    let tx1 = Transaction::new_signed_with_payer(
        &[
            instruction::transfer(&payer.pubkey(), &payer.pubkey(), 1_000),
            memo("Everstake bundle example: tx 1"),
        ],
        Some(&payer.pubkey()),
        &[&payer],
        blockhash,
    );
    // 3. The tip: a plain `SystemProgram::transfer` of at least Min Lamports to a tip
    //    account, in the LAST transaction, so it is never paid without the transactions
    //    before it. Keep the tip account out of Address Lookup Tables.
    let tx2 = Transaction::new_signed_with_payer(
        &[
            instruction::transfer(&payer.pubkey(), &tip_account, TIP_LAMPORTS),
            memo("Everstake bundle example: tx 2 (tip)"),
        ],
        Some(&payer.pubkey()),
        &[&payer],
        blockhash,
    );
    let transactions = [tx1, tx2];
    let signatures: Vec<Signature> = transactions.iter().map(|tx| tx.signatures[0]).collect();
    let encoded = transactions
        .iter()
        .map(encode_base58)
        .collect::<Result<Vec<_>>>()?;

    // 4. Send. The bundle goes to the next leader only; when that leader cannot take a
    //    bundle the call fails with -32001: wait a moment and resend (or fall back to
    //    `sendTransaction` for each transaction).
    let mut attempt = 1;
    let bundle_id = loop {
        match landing.call("sendBundle", json!([encoded])).await? {
            Ok(id) => {
                break id
                    .as_str()
                    .context("sendBundle: expected a string")?
                    .to_owned();
            }
            Err(e) if e.code == NO_RELAY_AVAILABLE && attempt < MAX_ATTEMPTS => {
                println!("Attempt {attempt}: {e}; retrying");
                attempt += 1;
                tokio::time::sleep(RETRY_DELAY).await;
            }
            Err(e) => bail!("sendBundle failed: {e}"),
        }
    };
    println!("Bundle sent, id: {bundle_id}");
    for (i, signature) in signatures.iter().enumerate() {
        println!("  tx {}: {signature}", i + 1);
    }

    // 5. Track landing. `getBundleStatuses` is not supported yet, so check a signature on a
    //    regular Solana RPC: the bundle is atomic, one landed transaction means all landed.
    let deadline = Instant::now() + LANDING_TIMEOUT;
    while Instant::now() < deadline {
        tokio::time::sleep(Duration::from_secs(2)).await;
        let statuses = solana_client.get_signature_statuses(&signatures).await?;
        if let Some(status) = statuses.value.into_iter().flatten().next() {
            match status.err {
                None => println!("Bundle landed in slot {}", status.slot),
                Some(err) => println!("Bundle landed in slot {} with error: {err}", status.slot),
            }
            return Ok(());
        }
    }
    println!(
        "Bundle not seen on-chain within {}s; its blockhash has expired. Build a new bundle and resend.",
        LANDING_TIMEOUT.as_secs()
    );
    Ok(())
}

/// Serialize a transaction and encode it as base58, the encoding `sendBundle` takes.
fn encode_base58(transaction: &Transaction) -> Result<String> {
    let wire = wincode::serialize(transaction)
        .map_err(|e| anyhow!("failed to serialize transaction: {e}"))?;
    if wire.len() > MAX_BUNDLE_TX_SIZE {
        bail!(
            "transaction size {} exceeds the bundle limit of {MAX_BUNDLE_TX_SIZE} bytes",
            wire.len()
        );
    }
    Ok(bs58::encode(wire).into_string())
}

fn memo(text: &str) -> Instruction {
    Instruction {
        program_id: pubkey!("MemoSq4gqABAXKb96qnH8TysNcWxMyWCqXgDLGmfcHr"),
        accounts: vec![],
        data: text.as_bytes().to_vec(),
    }
}

/// A JSON-RPC error returned by the bundle endpoint.
#[derive(Debug)]
struct RpcError {
    code: i64,
    message: String,
}

impl fmt::Display for RpcError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} ({})", self.message, self.code)
    }
}

impl std::error::Error for RpcError {}

struct BundleClient {
    http: reqwest::Client,
    url: &'static str,
    key: String,
}

impl BundleClient {
    /// One JSON-RPC call. Outer error: transport or HTTP failure. Inner error: the
    /// endpoint's JSON-RPC error (always sent with HTTP 200).
    async fn call(&self, method: &str, params: Value) -> Result<Result<Value, RpcError>> {
        let request = json!({ "jsonrpc": "2.0", "id": 1, "method": method, "params": params });
        let response = self
            .http
            .post(self.url)
            .header(reqwest::header::CONTENT_TYPE, "application/json")
            .header(BUNDLE_AUTH_HEADER, &self.key)
            .body(serde_json::to_vec(&request)?)
            .send()
            .await?;
        let status = response.status();
        let body = response.bytes().await?;
        if !status.is_success() {
            bail!(
                "{method}: HTTP {status}: {}",
                String::from_utf8_lossy(&body)
            );
        }
        let mut reply: Value = serde_json::from_slice(&body).with_context(|| {
            format!("{method}: invalid JSON: {}", String::from_utf8_lossy(&body))
        })?;
        if let Some(error) = reply.get("error") {
            return Ok(Err(RpcError {
                code: error["code"].as_i64().unwrap_or_default(),
                message: error["message"].as_str().unwrap_or_default().to_owned(),
            }));
        }
        Ok(Ok(reply["result"].take()))
    }
}
