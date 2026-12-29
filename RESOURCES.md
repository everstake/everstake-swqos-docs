# RPC
**Everstake Landing Tip Payment Accounts:**
- `4ZRCu9XrQ86LYmy2VmHrRCtqwpUYiMW4n3b2tGQUMGVJ`
- `4VdKpAZUL6zBrbK5eXEQxyzEAKKSiR6tbUBEVe2rVGGF`
- `8m52D4KzegTKVgEeayCFAHLChw6T2AwVRu5K8T7bFzv9`
- `7fB3EnVHDbt6Q8Kt1uFR9vgHopb7NMXCJCKMVBhfGKNr`
- `AgW5NowXzQEdk7XSB9h3xaJfAQkERFhs2vDYEeD1Fx88`
- `AA8EFFW8iufUnsSmw26tqhAqpzRHHG593AQYb9Fdm4tx`
- `5HoMtKHvmndCSr6i5eBfAPAa5sQw2ebfZwLideoj4Dnp`
- `EjNbhHx1L6Dv3au5SaBafcZKgH2gAoUPzDqogJJXd6sb`
- `3SsHEqGEcpH1nCZAaGkaGhkGbXitddHhZ9GJthnqLmxw`
- `4tu7XL1FDjYw4PcL2KWh6bafDWDHWvG6Q7SVkfHY9Bao`

The same list is returned by the `getTipAccounts` method of the [bundle endpoint](README.md#bundles).

**Everstake Landing RPC Endpoints**

Use the location closest to your servers.
- **FRA**
  - `https://fra-swqos.everstake.com`
  - `http://fra-swqos.everstake.com`
- **AMS**
  - `https://ams-swqos.everstake.com`
  - `http://ams-swqos.everstake.com`
- **LON**
  - `https://lon-swqos.everstake.com`
  - `http://lon-swqos.everstake.com`
- **DUB**
  - `https://dub-swqos.everstake.com`
  - `http://dub-swqos.everstake.com`
- **NY**
  - `https://ny-swqos.everstake.com`
  - `http://ny-swqos.everstake.com`
- **SGP**
  - `https://sgp-swqos.everstake.com`
  - `http://sgp-swqos.everstake.com`
- **TYO**
  - `https://tyo-swqos.everstake.com`
  - `http://tyo-swqos.everstake.com`

`main-swqos.everstake.com` is retired and answers with HTTP 410: switch to one of the regional endpoints above.

**Bundle endpoint:** add the `/api/v1/bundles` path to any RPC endpoint, e.g. `http://fra-swqos.everstake.com/api/v1/bundles`. See [Bundles](README.md#bundles).

**Important**: Always use the correct protocol (http/https) for the appropriate port. For example, port 443 only works with HTTPS.

**Min Lamports**
- `1000000` (0.001 SOL), for single transactions and bundles alike, in one transfer to a Tip Payment Account

**Special RPC Node Flag**
To send all transactions to a single leader (instead of following the leader schedule), the RPC node must include:
`--rpc-send-transaction-tpu-peer <SocketAddr>`
where `<SocketAddr>` is the Everstake Landing QUIC endpoint you receive when your pubkey is whitelisted (see [QUIC](#quic) below).

# QUIC
To access **QUIC endpoints**, please refer to [this guide](https://docs.blockspace.everstake.com/swqos/quickstart#path-2--quic-lowest-latency-custom-client).
