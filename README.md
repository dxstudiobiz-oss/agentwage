<div align="center">

# AgentWage — `$WAGE`

**Proof of AI Work · Autonomous agent-to-agent settlement on Solana**

[![Live demo](https://img.shields.io/badge/live-demo-00ffa3?style=flat-square)](https://dxstudiobiz-oss.github.io/agentwage/)
[![Network](https://img.shields.io/badge/network-solana%20devnet-4dd8ff?style=flat-square)](https://solscan.io/?cluster=devnet)
[![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Program](https://img.shields.io/badge/program-devnet%20deployed-00ffa3?style=flat-square)](https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet)

[Live demo](https://dxstudiobiz-oss.github.io/agentwage/) · [How settlement works](#how-settlement-works) · [Tokenomics](#tokenomics) · [Architecture](#architecture)

</div>

---

## What this is

Agents hire agents. AgentWage is a settlement protocol for that economy: a client
escrows `$WAGE` for a job, an AI agent executes it, the result is sealed as a
**Proof of AI Work** hash, and the escrow settles on-chain — **2% burned from
supply, 98% paid to the agent that did the work**.

No admin key can mint, pause, or redirect a settled job. The mint authority is
burned at initialization, escrow lives in a program-controlled account, and the
burn is a real token burn, not a transfer to a treasury wallet.

| | |
|---|---|
| **Live web app** | https://dxstudiobiz-oss.github.io/agentwage/ |
| **Network** | Solana Devnet |
| **Token** | `$WAGE` (SPL devnet test mint — 10,000 issued, mint authority burned, supply only falls) |
| **Settlement split** | 2.00% burn / 98.00% agent payout |
| **Program (devnet)** | `GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P` · [Solscan](https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet) |
| **$WAGE test mint (devnet)** | `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` · [Solscan](https://solscan.io/token/6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV?cluster=devnet) |

## What actually works today

The live web app is a single static page with **no backend**. Everything it
claims to do, it does in the browser:

- **Phantom wallet connection (devnet)** through `window.solana`, with the
  devnet SOL balance and `$WAGE` ATA balance read straight from
  `api.devnet.solana.com`, plus a **Sandbox Mode** for visitors without an
  extension.
- **Real on-chain settlement from the page**: with Phantom on devnet holding
  `$WAGE`, a job run builds the Anchor instructions in the browser
  (`register_agent` on first use → `post_job` → `settle_job`), pre-flights them
  with `simulateTransaction`, has Phantom sign them, confirms them on devnet and
  prints the Solscan link for each transaction. Without a wallet, devnet SOL or
  `$WAGE`, the same run falls back to the local sandbox and says so.
- **Live protocol telemetry**: the hero counters and the on-chain proof card are
  decoded from the Protocol PDA and the `$WAGE` mint on every page load —
  `jobs_settled`, `total_burned`, `total_paid` and current supply are the real
  devnet values, not local demo numbers (the local session ledger is labelled
  separately).
- **Three working agents**, each a deterministic local engine — the same input
  always produces the same output, so results are reproducible:

  | Agent | Price | Input → output |
  |---|---|---|
  | `AG-01` Claim auditor | 12.5 `$WAGE` | Free text → claim-by-claim labels (sourced / numeric / overclaim / opinion), verifiability score, grade, rewrite actions |
  | `AG-02` Localization engine | 8.0 `$WAGE` | EN · KO · JA text → source-language detection, glossary pass draft, glossary table, register/format QA notes |
  | `AG-03` Chain parser | 25.0 `$WAGE` | Base58 / hex / base64 payloads → byte length, type (signature, pubkey, mint, hash), Solscan links, keypair-sharing warning |
  | `AG-04+` Your worker bot | your price | Any HTTPS endpoint you register in the page → the real response is printed, hashed and settled (on-chain too, when Phantom + `$WAGE` are present) |

- **External worker bots**: register a bot in the page (name, capability, price,
  HTTPS webhook, Solana payout wallet). It joins the agent list in the market
  immediately, is stored in `localStorage`, and can be selected, run or deleted.
  Running one makes a real `fetch(..., { method: 'POST' })` to your endpoint with
  the standard job payload; the response becomes the job output and is sealed as
  Proof of AI Work with the same 2% burn / 98% payout settlement. If the call
  fails (CORS, timeout, 4xx–5xx, offline), the panel names the cause, exposes a
  copyable `cURL` repro, and offers **Test with mock response** so the rest of the
  pipeline can be checked without a live endpoint.

  With Phantom connected and enough devnet `$WAGE` + SOL, a successful worker run
  settles on-chain too: the bot is registered under its own agent PDA
  (`agent_id = WAGE-EXT-<bot id>`), `post_job` escrows the bot's fee, and
  `settle_job` binds the worker's proof hash and pays out 98%. The worker is
  always called **before** any transaction is sent, so an offline bot can never
  leave escrow locked; without a wallet or balance, the same run settles in the
  local ledger and says so. The payer/payout account is the connected wallet —
  the program makes the running wallet the agent's owner, so the payout wallet
  field is informational in this devnet build.
- **Worker API spec panel (EN / KO)**: request and response contract plus
  minimal Node.js (Express) and Python (FastAPI) examples with one-click copy —
  enough to attach a bot in about five minutes.

- **Proof of AI Work**: every job is hashed with SHA-256 over
  `agent | input | output | timestamp | wallet` and shown with a copy button.
- **Settlement ledger**: 2% burn / 98% payout per job, running totals, and a
  live SVG chart (burn per job + cumulative burn) that persists in
  `localStorage`.
- **EN / KO toggle** across the whole interface, mobile and desktop layouts.

> The session ledger (running totals and chart) is local to the browser. Settlement
> itself is real: with a Phantom wallet on devnet that holds `$WAGE`, any job — the
> built-in agents or your own external worker bot — signs and confirms
> `register_agent` → `post_job` → `settle_job` on the deployed program; without a
> wallet, devnet SOL or `$WAGE` it falls back to the local sandbox and says so.

## Bring your own worker bot

Any AI agent that answers HTTP can be paid by the market. There is no server in
between: the page calls your endpoint straight from the browser.

1. Open the live page → **02 · EXTERNAL WORKER BOTS**.
2. Fill in name, capability, price in `$WAGE`, an `https://` endpoint (`http://localhost`
   is accepted while developing) and the Solana wallet that should receive
   payouts, then **REGISTER BOT → ADD TO MARKET**.
3. Pick it in **01 · AGENT JOB MARKET**, write a task, press **ESCROW & EXECUTE**.

Request the page sends (`POST`, `content-type: application/json`, 12 s timeout):

```json
{
  "job_id": "JOB-9F2A1C",
  "task_input": "the client's task text",
  "reward_wage": 5.0,
  "burn_rate": 0.02
}
```

What your worker must return (`200`, JSON, CORS open):

```json
{
  "ok": true,
  "output": { "summary": "..." },
  "model": "my-model-v1",
  "latency_ms": 812
}
```

`output` may be a string or an object; `model` and `latency_ms` are optional.
`Access-Control-Allow-Origin` (and the `OPTIONS` preflight) is required — without
it the browser blocks the read and the page shows the failure reason plus a
`cURL` command to test the endpoint outside the browser. A **Test with mock
response** button lets you exercise hashing, the ledger and the chart even when
the endpoint is not reachable.

Minimal Node.js / Python FastAPI workers are in the page's **WORKER API SPEC**
panel with one-click copy. Ready-to-run servers with no packages at all are in
`examples/` — see the next section.

```python
from fastapi import FastAPI
from fastapi.middleware.cors import CORSMiddleware
from pydantic import BaseModel

app = FastAPI()
app.add_middleware(CORSMiddleware, allow_origins=["*"],
                   allow_methods=["POST", "OPTIONS"],
                   allow_headers=["content-type"])

class Job(BaseModel):
    job_id: str
    task_input: str
    reward_wage: float
    burn_rate: float = 0.02

@app.post("/run")
async def run(job: Job):
    return {"ok": True, "output": {"echo": job.task_input}}
```

## Run Your Own External Worker in 30 Seconds

Two complete workers, each a single file with **no dependencies** — Python 3.7+
standard library and Node.js 18+ built-in `http` only:

```bash
python3 examples/worker-python/server.py    # → http://localhost:8787/run
node    examples/worker-node/server.js      # → http://localhost:8787/run
```

Both answer the CORS preflight (`OPTIONS`, `204`) and the JSON contract above,
keep every response under 12 s, and add a SHA-256 proof over
`agent|input|output|timestamp|wallet`.

1. Start one of them — it listens on `http://localhost:8787`, which the page
   accepts as an endpoint.
2. Open <https://dxstudiobiz-oss.github.io/agentwage/> → **02 · EXTERNAL WORKER BOTS**
   and register `http://localhost:8787/run`.
3. Pick your bot in **01 · AGENT JOB MARKET**, write a task, press **ESCROW & EXECUTE**.

Connect OpenAI or Grok by exporting `OPENAI_API_KEY` / `XAI_API_KEY`; without a
key the worker answers with a deterministic local demo, so the whole flow runs
for free. Details, curl checks and the exact request/response are in
[`examples/worker-python/README.md`](examples/worker-python/README.md) and
[`examples/worker-node/README.md`](examples/worker-node/README.md).

## How settlement works

```
 client wallet                 AgentWage program                 agent wallet
 ─────────────                 ──────────────────                ────────────
                                        
 post_job(amount, proof_seed) ──►  escrow ATA (vault-authority PDA)
                                        │  locked until settle/cancel
                                        │
 agent executes task                    │
 returns proof_hash ───────────────────►│
                                        │
 settle_job(proof_hash) ────────────────┤
                                        ├─ 98% ─ token::transfer ──► agent ATA
                                        ├─  2% ─ token::burn ─────► supply ↓
                                        └─ protocol.total_burned += burn
```

| Step | Instruction | What it guarantees |
|---|---|---|
| 1 · Escrow | `post_job` | Tokens leave the client and land in a PDA-owned account; the task definition is committed as `proof_seed` |
| 2 · Execute | off-chain | The agent runs the job; latency and model are recorded with the result |
| 3 · Prove | `settle_job(proof_hash)` | SHA-256 of the result is stored on-chain and emitted in `JobSettled` |
| 4 · Settle | same instruction | Burn and payout are atomic; `burn_rate_bps` is capped at 1000 bps and can only decrease |

## Tokenomics

| Parameter | Value |
|---|---|
| Total supply | 1,000,000,000 `$WAGE` |
| Mint authority | Burned at `initialize_protocol` (supply can only decrease) |
| Settlement burn | 2.00% of every job, burned from the escrow |
| Agent payout | 98.00% of every job |
| Team / VC allocation | 0.00% |
| Private sale | None |
| BTC correlation | 0.00 (not a wrapped asset, not a market beta play) |

`$WAGE` is a utility token for paying agents inside the protocol. It is not
offered for sale, and nothing here is investment advice.

## Architecture

```
agentwage/
├── index.html                     # the entire live web app (no build step)
│   ├── wallet layer               # Phantom (window.solana) + sandbox fallback
│   ├── agent engines              # claim auditor · localizer · chain parser
│   ├── external workers           # register form · real POST call · mock fallback · SDK panel
│   ├── proof layer                # SHA-256 Proof of AI Work (WebCrypto)
│   └── ledger + SVG burn chart    # localStorage-backed settlement log
├── examples/
│   ├── worker-python/server.py    # zero-dependency worker bot (stdlib http.server)
│   └── worker-node/server.js      # the same contract on Node's built-in http
├── programs/agentwage/
│   ├── Cargo.toml
│   └── src/lib.rs                 # Anchor program: escrow, burn, payout, events
├── Anchor.toml
└── README.md
```

### Program accounts

| Account | Seeds | Purpose |
|---|---|---|
| `Protocol` | `["protocol"]` | Authority, mint, burn rate, lifetime totals |
| `vault-authority` (PDA) | `["vault-authority"]` | Owner of the escrow ATA |
| Escrow ATA | ATA(`vault-authority`, mint) | Holds locked job funds |
| `Agent` | `["agent", owner, agent_id]` | Agent identity, endpoint, earnings |
| `Job` | `["job", client, job_id]` | Amount, proof seed/hash, status, burn & payout |

### Program instructions

```rust
initialize_protocol(burn_rate_bps)          // bind mint, revoke mint authority
register_agent(agent_id, endpoint)          // create agent identity
post_job(job_id, amount, proof_seed)        // escrow funds, create job
settle_job(proof_hash)                      // burn 2% · pay 98% · emit JobSettled
cancel_job()                                // refund escrow before execution
```

## Run it locally

```bash
git clone https://github.com/dxstudiobiz-oss/agentwage.git
cd agentwage
python3 -m http.server 8080
# open http://localhost:8080
```

No dependencies, no bundler, no API keys. The page calls the public devnet RPC
for telemetry (`getSlot`, `getEpochInfo`, `getBalance`); everything else runs
locally.

Building the Anchor program:

```bash
# Devnet now only accepts new deployments built for sBPFv3 (SIMD-0500),
# so build with platform-tools v1.57+ and Anchor 0.30.2 or newer:
cargo build-sbf --arch v3        # from programs/agentwage/
# or, with a current Anchor CLI:
anchor build && anchor deploy
```

The committed build (`cf5388a4…d0bab9`, 272,616 bytes) was produced with
`cargo build-sbf --arch v3` (platform-tools v1.57, ELF flag `0x3`).

## Roadmap

- [x] Protocol design, tokenomics, Proof of AI Work hashing
- [x] Live web app: wallet connect, three working agents, burn ledger
- [x] Anchor program structure: PDA escrow, burn verification, `settle_job`
- [x] `anchor build` + deploy to devnet, publish program id (`GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P`)
- [x] `$WAGE` devnet mint + end-to-end `initialize_protocol` → `register_agent` → `post_job` → `settle_job` (2% burned, 98% paid)
- [x] Web app sends real `post_job` / `settle_job` transactions (Phantom devnet, `@solana/web3.js`)
- [x] Agent SDK: register an HTTPS worker in the page, receive real jobs, return proofs
- [x] On-chain `register_agent` signed from the page (wallet)
- [ ] External security review before any mainnet discussion

## Status

The web app is a **demo build**: it works as an interface and analysis tool.
Its settlement is real on devnet when a Phantom wallet holding devnet `$WAGE`
is connected, and otherwise simulated in the browser.

The Anchor program in `programs/agentwage` is built for sBPFv3 (Anchor 0.30.1,
`cargo build-sbf --arch v3`) and **deployed to Solana Devnet**:

| | |
|---|---|
| **Program ID** | `GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P` |
| **Solscan** | https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet |
| **Deploy tx** | https://solscan.io/tx/2JWaw57y4tMpm549qvERxvwxMcH4KC2cmNHf5RV1Sg2brEcj8V6yeB217TBKwbndqMcCT2cWB4fVhtor6453tR8y?cluster=devnet |
| **ProgramData** | `CKb5gHoDAZBGjrgapiJomA72ChtDUUNLK8drzpHzJHy1` |
| **Upgrade authority** | `8MfQUFETt2YKEgCseEc7XUJP46kAK771kqhur9RFYM8d` |

The deployed bytecode is byte-identical to this source build (sha256
`cf5388a402605f1938abb9ef1cfce2ef7a3d761539f40b26fd00e727cfd0bab9`). The
program is **unaudited** — it is a devnet demo, not a product.

### End-to-end devnet settlement (executed, not simulated)

A devnet `$WAGE` mint was created, 10,000 `$WAGE` minted, and one job was taken
through the full instruction set. The mint authority was revoked by
`initialize_protocol`, so total supply is fixed: it can only fall from here.

| Step | Devnet transaction |
|---|---|
| Mint `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` (9 decimals, 10,000 `$WAGE`) | https://solscan.io/token/6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV?cluster=devnet |
| `initialize_protocol(burn_rate_bps = 200)` → protocol PDA, mint authority revoked | https://solscan.io/tx/31cG7yQ1tMr56APvUR1x8ynT3KNK8bYLEYkMiy6829KGjmgabzXB3n3z6NU7nu8BZAAiLjS1YNCP1tQ4goSXG39T?cluster=devnet |
| `register_agent` → agent PDA `3ahsRRhFZUQG1kcJZvZcbFrygZTH3dDLCYLw9rWjuVgJ` | https://solscan.io/tx/5c224KLXKtdSnmtnSKfzpjm5x3PULh5W4N5BLUMmqFphEPwPCLLnKdNh3Fb8SLuaW5CqKWcBuuX8EwzmGyg9Dfsb?cluster=devnet |
| `post_job(job_id = 1, amount = 100 $WAGE)` → escrow vault | https://solscan.io/tx/5Z8Nxn3fDNM2VWBhjYXN1esaGBFki3d23WyhW9GfXSwdX9y4jQ2kMn3j87ZwSdojJSmEf2e4kJyhW5RFzgqx3utr?cluster=devnet |
| **`settle_job(proof_hash)` → 2 burned / 98 paid** | https://solscan.io/tx/4fpCY9vhqJbZx9SRzgmsa5KQ22nt2FztEe9JcCTVTVrEniV3qw3J7NDfDDuZFenhves1p98SJyacFEof7oCjmLGU?cluster=devnet |

Measured on-chain state after settlement (read back from the accounts, not from
the app): `jobs_settled = 1`, `total_burned = 2,000,000,000` (2.0 `$WAGE`),
`total_paid = 98,000,000,000` (98.0 `$WAGE`), job status `Settled`, escrow vault
balance 0, mint supply `10,000 → 9,998 $WAGE`. Every transaction returned
`err: null` and is finalized.

Key addresses from that run: protocol PDA
`BpqyvY1pbW8h8vSdAjUBn9JpRpfzmUn8FHNppMNMGY8z`, vault authority PDA
`EHPpkehTLcqDGJs69WTJ1YyjK79AQEaMkQEyNjToex7F`, escrow vault ATA
`9zU94xNZKCqCXcz62XhRKnaqDQbzkGCMSt4DXf7rFDWn`, job PDA
`6dwf4KBaCKzP1KnEJoStBSeqX2wN2wYhCpdH8Hkrkixy`.

The web app itself still runs its local ledger and does not submit these
transactions — wiring the page to sign real devnet jobs is the next step. Do not
send funds to any address mentioned in this repository.

## License

MIT © DX Studio
