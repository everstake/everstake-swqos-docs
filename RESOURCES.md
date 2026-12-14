# RPC
**Everstake Landing Tip Payment Accounts:**
- `J4cL8c22KNLHwheuWxK1SCYBWASWPGhEi6xvcGyf6o3S`
- `EzuhsszPxRUHBwGPXtKoqCB58EiTJ1QiYA2XrhbUEFbr`
- `7wsUm2VDopGDFyXkyhmgUh9V15QkEvnyqbgUPcagLcw2`
- `Cy3WAM9NdjFG3kXCxXmD17WmtJMBKVpoBXabkSm88Xdt`
- `BEEya88mme6JJ4rgshBR23eiDHmygUii9opUHE3qxnqK`
- `Gq21dPAGVuuZucqBQeCkfbbqoEowL1t88igZekJ93CRu`
- `79HFWkNoPhotXuFYi1ksuK5hE7AUnKasafP6c71hS9sM`
- `Cp4pCm5JjDaZ4gXB8eSjNJvQ8eg7uK6awgjveofrSATz`
- `DMHQ51qK2wChtDEUED54cqzbSLMLGvTygQCv5uLTUmZP`
- `GDnz7cAA7hKEFmDyrk6mz3drybHWc3Gn14y9LCsvvtjE`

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
