# Everstake Landing Client

Ultra-low latency Solana transaction submission with multi-path routing.

Everstake Landing is a low-latency transaction relay that supports three submission modes:
- **RPC**: Submit signed Solana transactions via a standard JSON-RPC interface.
- **Bundles**: Submit up to 5 transactions that land atomically, in order, via a Jito-compatible `sendBundle` endpoint.
- **QUIC**: Submit Solana transactions via a direct, low-latency QUIC connection.

**Multi-path routing:** Your transaction is submitted across all pathways (QUIC, Jito, Harmonic, Rakurai, etc.) simultaneously, maximizing the chance it lands on-chain.

This repository documents all three modes and provides runnable examples for each.

---

## Priority inclusion

Tipping controls how your transaction is routed and prioritized for landing on-chain:

- **With a tip**: Adding a tip instruction (a `SystemProgram::transfer` to one of the [Tip Payment Accounts](RESOURCES.md)) prioritizes your transaction for delivery to current and upcoming leaders, increasing its landing rate.
- **Without a tip (prepaid subscription customers)**: Your transaction is still forwarded, but routed via SWQoS only (single path), with no multi-path fanout and no priority boost.


See [Min Lamports](RESOURCES.md) for the minimum tip amount and [Tip Payment Accounts](RESOURCES.md) for the destination Pubkeys.

---

## RPC Path

### What is it?
The Everstake Landing RPC endpoint is a proxy for sending signed Solana transactions. It speaks standard Solana JSON-RPC and forwards your transactions to current and future leaders for reliable delivery.

**Key points:**
- No API key required.
- Your transaction must include a “transfer” instruction with [Min Lamports](RESOURCES.md) to one of these Pubkeys: [Tip Payment Accounts](RESOURCES.md). Without this instruction, your transaction will be dropped.
- Please do not add the tip address to the AddressLookupTable.
- The endpoint for the Everstake Landing RPC is listed in [RPC Endpoints](RESOURCES.md).
- **No preflight checks**: Everstake Landing does not perform preflight simulation — transactions are forwarded as-is. Ensure your transaction is valid before submitting.
- **Default rate limit**: 10 transactions per second (TPS) per fee payer (the transaction's first signer). Contact Everstake if you need a higher limit.
- **Memo (optional)**: You can attach a memo to your transaction to include an invoice number, order ID, or any custom reference. Memos are permanently recorded on-chain and visible in transaction logs and explorers, making it easy to reconcile payments with your internal systems. See [Payment with Memo](https://solana.com/docs/payments/send-payments/payment-with-memo) and the [rpc.rs](src/bin/rpc.rs) example for details.

**Connection & Performance:**
- Both HTTP/1.1 and HTTP/2 use **persistent connections** by default — the TCP connection stays open and is reused for subsequent requests, eliminating handshake overhead.
- Our endpoints support **HTTP/2**, which provides multiplexing (multiple requests over a single connection) and header compression for better performance.
- For lowest latency over HTTP, use `http://` with HTTP/2 prior knowledge (h2c). See [rpc.rs](src/bin/rpc.rs) for an example.
- HTTPS endpoints also support HTTP/2 (negotiated via ALPN) with minimal encryption overhead.

### How it works
1. You build and sign a Solana transaction in your client.
2. You include a tip instruction (a simple `SystemProgram::transfer`) paying lamports to a designated Everstake Landing tip account [Tip Payment Accounts](RESOURCES.md).
3. You submit the transaction via a standard `sendTransaction` call to the Everstake Landing RPC endpoint [RPC Endpoints](RESOURCES.md).
4. Everstake Landing forwards the transaction for fast, reliable delivery.

### Quick start: Transaction example (Rust)
This repo includes a minimal Rust binary (`rpc.rs`) that:
- Loads your keypair.
- Builds a transaction that tips the Everstake Landing tip account and transfers 1000 lamports to yourself.
- Sends the transaction via an RPC URL.

**Run the RPC example:**
```bash
cargo run --bin rpc
```

**Expected output:**
- `Transaction with signature: "your tx signature" was sent successfully`

**Important:**
- For production use, you must set the real Everstake Landing RPC endpoint and the real tip Pubkey in the example code.

---

## Bundles

### What is it?
A bundle is a group of up to 5 signed transactions that land atomically, in the order you give, in the same block — or not at all. Everstake Landing accepts bundles through a Jito-compatible JSON-RPC endpoint and delivers them to the upcoming leader.

Use a bundle when your transactions must execute together (for example, a setup transaction and the trade that depends on it). For a single transaction, use the [RPC Path](#rpc-path).

**Key points:**
- **Endpoint:** `POST <RPC endpoint>/api/v1/bundles` — any [RPC Endpoint](RESOURCES.md) with the `/api/v1/bundles` path, e.g. `http://fra-swqos.everstake.com/api/v1/bundles`. `sendBundle` sent to the RPC root URL is not supported.
- **Bundle key required:** send the bundle key issued to you by Everstake in the `x-bundle-auth` header. Bundles without a valid key are rejected. Contact Everstake to get a key, and keep it private.
- **Tip required:** one of your transactions must include a `SystemProgram::transfer` of at least [Min Lamports](RESOURCES.md) (1,000,000 lamports) to one of the [Tip Payment Accounts](RESOURCES.md) (also returned by `getTipAccounts`). Smaller transfers do not count as a tip. Put the tip in the **last** transaction, pick a tip account at random for every bundle, and do not add the tip address to an Address Lookup Table.
- **Your tip goes to the auction:** when a bundle is delivered through a block engine, Everstake forwards your tip to the block-engine auction as one extra transaction appended to the end of your bundle. A higher tip improves your bundle's position in that auction.
- **Up to 4 transactions recommended:** the hard limit is 5, but a 5-transaction bundle leaves no room for the appended tip transaction, so block engines will not prioritize it.
- **Transaction format:** fully signed, legacy or v0, **base58**-encoded (other encodings are not supported), at most 1232 bytes each, all built on a recent blockhash.
- **No preflight checks:** bundles are not simulated. A bundle in which any transaction fails is not included at all.
- **Next leader only:** a bundle is delivered to the next leader only. If that leader cannot take a bundle, `sendBundle` returns error `-32001`; retry after about 0.5 s (leaders rotate every 4 slots, ~1.6 s), or send your transactions individually with `sendTransaction`.
- **Rate limits** (counted in transactions, not bundles):
  - 5 transactions per second per bundle key (burst of 10).
  - 1.25 transactions per second per fee-payer wallet (burst of 5, i.e. one full bundle).
  - Contact Everstake if you need higher limits.
- **Duplicates:** the same bundle sent again within 400 ms returns the same bundle ID and is not delivered twice.

### Methods

| Method | Params | Result |
|--------|--------|--------|
| `sendBundle` | `[["<base58 tx 1>", "<base58 tx 2>", ...]]` | Bundle ID: hex SHA-256 of the transactions' signatures (same as Jito) |
| `getTipAccounts` | `[]` | Tip Payment Accounts (same list as [RESOURCES.md](RESOURCES.md)) |
| `getBundleStatuses` | `[["<bundle id>", ...]]` (up to 5 IDs) | Not supported yet: `null` for every ID |

**Request:**
```bash
curl -X POST http://fra-swqos.everstake.com/api/v1/bundles \
  -H 'Content-Type: application/json' \
  -H 'x-bundle-auth: <YOUR_BUNDLE_KEY>' \
  -d '{"jsonrpc":"2.0","id":1,"method":"sendBundle","params":[["<base58 tx 1>","<base58 tx 2>"]]}'
```

**Response:**
```json
{"jsonrpc":"2.0","id":1,"result":"<bundle id>"}
```

### Errors
JSON-RPC errors are returned with HTTP status 200 and an `error` object:

| Code | Meaning | What to do |
|------|---------|------------|
| `-32602` | Invalid bundle: not 1–5 transactions, invalid base58 or transaction, or no tip to a Tip Payment Account | Fix the bundle |
| `-32002` | Missing or unknown bundle key | Check the `x-bundle-auth` header |
| `-32000` | Rate limit exceeded | Back off and resend later |
| `-32001` | No bundle route to the next leader, or the tip is too small to forward to a block engine | Retry shortly, raise the tip, or send the transactions individually |
| `-32601` | Unknown method | Use `sendBundle`, `getTipAccounts` or `getBundleStatuses` |
| `-32700` | Request body is not valid JSON-RPC | Fix the request |

### How it works
1. You build and sign your transactions on the same recent blockhash; the last one tips a [Tip Payment Account](RESOURCES.md).
2. You base58-encode them and send them in one `sendBundle` call to `<RPC endpoint>/api/v1/bundles`, with your key in the `x-bundle-auth` header.
3. Everstake Landing delivers the bundle to the next leader and returns its bundle ID.
4. You confirm landing by checking any of the bundle's signatures on a standard Solana RPC.

### Quick start: Bundle example (Rust)
This repo includes a minimal Rust binary (`bundle.rs`) that:
- Loads your keypair and fetches the tip accounts with `getTipAccounts`.
- Builds a 2-transaction bundle: a self-transfer of 1000 lamports, then the tip to a random tip account.
- Sends it with `sendBundle`, retrying on `-32001`.
- Waits until the bundle lands, using `getSignatureStatuses`.

**Run the bundle example:**
```bash
EVERSTAKE_BUNDLE_KEY=<YOUR_BUNDLE_KEY> cargo run --bin bundle
```
Set `KEYPAIR=/path/to/keypair.json` to use a keypair other than `~/.config/solana/id.json`.

**Expected output:**
```
Tip account: <tip account>
Bundle sent, id: <bundle id>
  tx 1: <signature>
  tx 2: <signature>
Bundle landed in slot <slot>
```

**Important:**
- The example uses the FRA endpoint; set `BUNDLE_URL` in the example code to the [RPC Endpoint](RESOURCES.md) closest to you.
- The keypair pays the network fees and the tip (1,000,000 lamports, the minimum), so it must be funded. Raise `TIP_LAMPORTS` to compete in busier auctions.

---

## QUIC Path

### What is it?
The Everstake Landing QUIC endpoint offers a direct, low-latency path for submitting signed Solana transactions. It uses the QUIC protocol to stream transactions directly to Everstake Landing relay, which then forward them to network leaders. This path is ideal for latency-sensitive applications.

**Key points:**
- No API key required.
- The QUIC path provides lower latency compared to RPC.
- You must authorize your pubkey to connect to Everstake Landing via Quic.
- **Tipping (optional):** Add a tip to prioritize your transaction and speed up its landing — see [Priority inclusion](#priority-inclusion).
- **Keep-Alive:** The connection has a keep-alive interval of 10 seconds.

**Connection Rate Limit:** New QUIC connections are limited to 16 per minute per source IP address. Please ensure your integration respects this limit to avoid connection errors or temporary blocks.

### How it works
1. You build and sign a Solana transaction in your client.
2. You establish a QUIC connection to an [Everstake Landing QUIC](RESOURCES.md) endpoint after we whitelist your pubkey. 
3. You send the raw, serialized transaction over the QUIC stream.
4. Everstake Landing forwards the transaction for fast, reliable delivery.

### Quick start: Transaction example (Rust)
This repo includes a minimal Rust binary (`quic.rs`) that demonstrates the QUIC path:
- Loads your keypair.
- Builds a simple transaction.
- Sends the transaction via a QUIC connection.

**Run the QUIC example:**
```bash
cargo run --bin quic
```

**Important:**
- The RPC node must include a special flag to send all transactions to a single leader instead of following the leader schedule:
  --rpc-send-transaction-tpu-peer `SocketAddr`, where `SocketAddr` - [Everstake Landing QUIC endpoint](RESOURCES.md)
  For RPC version 2.3 and above the --use-connection-cache flag must also be specified, since the new TPU client is not compatible with the Landing connection.
- For production use, you must configure the correct Everstake Landing QUIC endpoint in the example code.
- You must authorize your pubkey to connect to Everstake Landing via Quic. 
