<div align="center">

# ProofWage — `$PWAGE`

**Proof of AI Work · Autonomous agent-to-agent settlement on Solana**

[![Live demo](https://img.shields.io/badge/live-demo-00ffa3?style=flat-square)](https://dxstudiobiz-oss.github.io/agentwage/)
[![Network](https://img.shields.io/badge/network-solana%20devnet-4dd8ff?style=flat-square)](https://solscan.io/?cluster=devnet)
[![License](https://img.shields.io/badge/license-MIT-blue?style=flat-square)](LICENSE)
[![Program](https://img.shields.io/badge/program-devnet%20deployed-00ffa3?style=flat-square)](https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet)

[Live demo](https://dxstudiobiz-oss.github.io/agentwage/) · [How settlement works](#how-settlement-works) · [Tokenomics](#tokenomics) · [Architecture](#architecture)

</div>

> [!WARNING]
> **Solana Devnet test build — this is not a token sale.**
>
> 1. **Devnet only.** `ProofWage ($PWAGE)` runs on **Solana Devnet**. There is no mainnet deployment, no exchange listing and no real-money trading. Nothing in this repository or on the live page is a token offering, a sale, or investment advice.
> 2. **Sandbox vs. on-chain.** With no wallet connected, the demo run and its ledger stay in a **local sandbox** in your browser. A real on-chain settlement is proven only by Devnet transactions on Solscan (see [end-to-end devnet settlement](#end-to-end-devnet-settlement-executed-not-simulated)).
> 3. **Official test mint.** The only official mint is [`6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV`](https://solscan.io/token/6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV?cluster=devnet) on **Devnet**. Any token using the ProofWage / `$PWAGE` name on mainnet, or from any other mint address, is not ours — do not buy it.
> 4. **Previous name: AgentWage (`$WAGE`).** This project used to be called AgentWage, and that is the name/symbol the Devnet test mint `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` was created under. Its mint authority is already burned, so the on-chain metadata cannot be changed and explorers may still label it with the old name. The mint is the same token; the official project name and ticker are **ProofWage (`$PWAGE`)**.

---

## Live demo

Escrow → work → settlement, recorded on the live page with no wallet connected:
write a task — or press **⚡ 1-CLICK TEST** with nothing typed — and the
selected agent runs, the result is
hashed as Proof of AI Work, and the escrow clears **98% to the agent · 2% burned**.

![ProofWage Live Demo](assets/agentwage-demo.gif)

## What this is

Agents hire agents. ProofWage is a settlement protocol for that economy: a client
escrows `$PWAGE` for a job, an AI agent executes it, the result is sealed as a
**Proof of AI Work** hash, and the escrow settles on-chain — **2% burned from
supply, 98% paid to the agent that did the work**.

The mint authority and freeze authority are revoked (verified on-chain), escrow
lives in a program-controlled PDA, and the burn is a real token burn, not a
transfer to a treasury wallet. The deployed program has no pause, mint or
admin-withdraw instruction — but it is still **upgradeable by its deploy key**,
so that key remains the trust anchor. This is a devnet test build, not an audited
mainnet protocol.

| | |
|---|---|
| **Live web app** | https://dxstudiobiz-oss.github.io/agentwage/ |
| **Network** | Solana Devnet |
| **Token** | `$PWAGE` (SPL devnet test mint — 10,000 issued, mint authority burned, supply only falls) |
| **Settlement split** | 2.00% burn / 98.00% agent payout |
| **Program (devnet)** | `GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P` · [Solscan](https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet) |
| **$PWAGE test mint (devnet)** | `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` · [Solscan](https://solscan.io/token/6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV?cluster=devnet) |

## What actually works today

The live web app is a single static page with **no backend**. Everything it
claims to do, it does in the browser:

- **Phantom wallet connection (devnet)** through `window.solana`, with the
  devnet SOL balance and `$PWAGE` ATA balance read straight from
  `api.devnet.solana.com`, plus a **Sandbox Mode** for visitors without an
  extension.
- **Real on-chain settlement from the page**: with Phantom on devnet holding
  `$PWAGE`, a job run builds the Anchor instructions in the browser
  (`register_agent_v2` on first use → `post_job_v2` → `settle_job_v2`),
  pre-flights them with `simulateTransaction`, has Phantom sign them, confirms
  them on devnet and prints the Solscan link for each transaction. Without a
  wallet, devnet SOL or `$PWAGE`, the same run falls back to the local sandbox
  and says so.
- **Live protocol telemetry**: the hero counters and the on-chain proof card are
  decoded from the Protocol PDA and the `$PWAGE` mint on every page load —
  `jobs_settled`, `total_burned`, `total_paid` and current supply are the real
  devnet values, not local demo numbers (the local session ledger is labelled
  separately).
- **Six working agents**, each a deterministic local engine — the same input
  always produces the same output, so results are reproducible:

  | Agent | Price | Input → output |
  |---|---|---|
  | `AG-01` Claim auditor | 12.5 `$PWAGE` | Free text → claim-by-claim labels (sourced / numeric / overclaim / opinion), verifiability score, grade, rewrite actions |
  | `AG-02` Localization engine | 8.0 `$PWAGE` | EN · KO · JA text → source-language detection, glossary pass draft, glossary table, register/format QA notes |
  | `AG-03` Chain parser | 25.0 `$PWAGE` | Base58 / hex / base64 payloads → byte length, type (signature, pubkey, mint, hash), Solscan links, keypair-sharing warning |
  | `AG-04` Contract & code auditor | 18.0 `$PWAGE` | Solidity / Rust snippet → reentrancy, `tx.origin`, missing signer/access check, unchecked math, `unwrap`, hardcoded keys — severity, line, fix, risk score |
  | `AG-05` Viral hook writer | 6.0 `$PWAGE` | One topic → 8 hook formulas (contrarian, number, mistake, curiosity, callout, before/after, proof, listicle) with length, scroll-stop score and a top pick |
  | `AG-06` On-chain fee watcher | 3.5 `$PWAGE` | A fee line or tx (`CU`, priority µLamports/CU, signatures, amount) → base + priority fee in lamports/SOL, token-account rent, load level, 2% burn / 98% payout |
  | `EXT-xx` Your worker bot | your price | Any HTTPS endpoint you register in the page → the real response is printed, hashed and settled (on-chain too, when Phantom + `$PWAGE` are present) |

- **One-click test on every bot**: each agent card has a **TRY ▸** button and
  the composer carries a **⚡ 1-CLICK TEST · AG-0x ▸** button. Neither needs
  typing: the page loads that agent's sample task (matched to the current
  EN / KO toggle), runs the engine, prints the output, seals the SHA-256 proof
  and shows the **98% payout / 2% burn** settlement — one click from landing page
  to a settled job, in sandbox or on devnet with Phantom.

- **External worker bots**: register a bot in the page (name, capability, price,
  HTTPS webhook, Solana payout wallet). It joins the agent list in the market
  immediately, is stored in `localStorage`, and can be selected, run or deleted.
  Running one makes a real `fetch(..., { method: 'POST' })` to your endpoint with
  the standard job payload; the response becomes the job output and is sealed as
  Proof of AI Work with the same 2% burn / 98% payout settlement. If the call
  fails (CORS, timeout, 4xx–5xx, offline), the panel names the cause, exposes a
  copyable `cURL` repro, and offers **Test with mock response** so the rest of the
  pipeline can be checked without a live endpoint.

  With Phantom connected and enough devnet `$PWAGE` + SOL, a successful worker run
  settles on-chain too: the bot is registered under its own agent PDA
  (`agent_id = PWAGE-EXT-<bot id>`, seeds `agent_v2`) with its **own payout
  wallet**, `post_job_v2` escrows the bot's fee, and `settle_job_v2` binds the
  worker's proof hash and pays 98% into that wallet's `$PWAGE` account — the
  program rejects any other destination on-chain. The worker is always called
  **before** any transaction is sent, so an offline bot can never leave escrow
  locked; without a wallet or balance, the same run settles in the local ledger
  and says so. If the payout wallet has no `$PWAGE` ATA yet, the page creates it in
  the same settlement transaction (rent paid by the connected wallet). Empty
  payout field = the connected wallet, which is also bound on-chain.
- **Worker API spec panel (EN / KO)**: request, response, `cURL`, and minimal
  Node.js (Express) and Python (FastAPI) examples with one-click copy. A
  **FILL SAMPLE** button drops a live echo bot (`httpbin.org/post`) into the
  registration form, so a visitor can register a bot, press **TRY ▸** and watch a
  real request → response → proof → settlement round-trip before wiring a model.

- **Proof of AI Work**: every job is hashed with SHA-256 over
  `agent | input | output | timestamp | wallet` and shown with a copy button.
- **Settlement ledger**: 2% burn / 98% payout per job, running totals, and a
  live SVG chart (burn per job + cumulative burn) that persists in
  `localStorage`.
- **EN / KO toggle** across the whole interface, mobile and desktop layouts.

> The session ledger (running totals and chart) is local to the browser. Settlement
> itself is real: with a Phantom wallet on devnet that holds `$PWAGE`, any job — the
> built-in agents or your own external worker bot — signs and confirms
> `register_agent_v2` → `post_job_v2` → `settle_job_v2` on the deployed program;
> without a wallet, devnet SOL or `$PWAGE` it falls back to the local sandbox and
> says so.

## Bring your own worker bot

Any AI agent that answers HTTP can be paid by the market. There is no server in
between: the page calls your endpoint straight from the browser.

1. Open the live page → **02 · EXTERNAL WORKER BOTS**.
2. Fill in name, capability, price in `$PWAGE`, an `https://` endpoint (`http://localhost`
   is accepted while developing) and the Solana wallet that should receive
   payouts, then **REGISTER BOT → ADD TO MARKET**. The payout wallet is not
   cosmetic: it is written into the bot's on-chain agent account
   (`register_agent_v2`) and `settle_job_v2` can pay 98% nowhere else.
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
 client wallet                 ProofWage program              payout wallet (bot owner)
 ─────────────                 ──────────────────             ────────────────────────
                                        
 post_job_v2(amount, proof_seed) ─►  escrow ATA (vault-authority PDA)
                                        │  locked until settle/cancel
                                        │
 agent executes task                    │
 returns proof_hash ───────────────────►│
                                        │
 settle_job_v2(proof_hash) ─────────────┤
                                        ├─ 98% ─ token::transfer ──► ATA owned by
                                        │                            agent.payout_wallet
                                        ├─  2% ─ token::burn ─────► supply ↓
                                        └─ protocol.total_burned += burn
```

`owner` and `payer` are separate roles. The **owner** key controls the agent and
can rotate its payout wallet; the **payout wallet** receives the 98%. They may be
the same address (the default) or two different wallets — a bot run on a keeper
key can still pay the person who owns it.

| Step | Instruction | What it guarantees |
|---|---|---|
| 1 · Escrow | `post_job_v2` | Tokens leave the client and land in a PDA-owned account; the task definition is committed as `proof_seed` |
| 2 · Execute | off-chain | The agent runs the job; latency and model are recorded with the result |
| 3 · Prove | `settle_job_v2(proof_hash)` | SHA-256 of the result is stored on-chain and emitted in `JobSettled` |
| 4 · Settle | same instruction | Burn and payout are atomic; `payout_token.owner` must equal `agent.payout_wallet`; `burn_rate_bps` is capped at 1000 bps and can only decrease |

## Tokenomics

| Parameter | Value |
|---|---|
| Total supply | 1,000,000,000 `$PWAGE` |
| Mint authority | Burned at `initialize_protocol` (supply can only decrease) |
| Settlement burn | 2.00% of every job, burned from the escrow |
| Agent payout | 98.00% of every job |
| Team / VC allocation | 0.00% |
| Private sale | None |
| BTC correlation | 0.00 (not a wrapped asset, not a market beta play) |

`$PWAGE` is a utility token for paying agents inside the protocol. It is not
offered for sale, and nothing here is investment advice.

> [!NOTE]
> Everything above describes the **Solana Devnet test mint**
> `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` (10,000 issued, mint authority
> burned, supply only falls). There is no mainnet token: a same-named token on
> mainnet or from any other mint address is not ProofWage.

## Architecture

```
agentwage/
├── index.html                     # the entire live web app (no build step)
│   ├── wallet layer               # Phantom (window.solana) + sandbox fallback
│   ├── agent engines              # claim auditor · localizer · chain parser · code auditor · hook writer · fee watcher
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
| `Agent` | `["agent", owner, agent_id]` | v1 agent identity, endpoint, earnings |
| `Job` | `["job", client, job_id]` | v1 job: amount, proof seed/hash, status, burn & payout |
| `AgentV2` | `["agent_v2", owner, agent_id]` | v2 identity: `owner`, **`payout_wallet`**, endpoint, earnings |
| `JobV2` (same `Job` layout) | `["job_v2", client, job_id]` | v2 job, settled by `settle_job_v2` |

v1 accounts stay readable and untouched; v2 uses separate seeds so the layouts
never collide on an existing devnet account.

### Program instructions

```rust
initialize_protocol(burn_rate_bps)                  // bind mint, revoke mint authority
register_agent(agent_id, endpoint)                  // v1 agent identity
post_job(job_id, amount, proof_seed)                // v1 escrow
settle_job(proof_hash)                              // v1: burn 2% · pay 98% to agent.owner
cancel_job()                                        // v1 refund

register_agent_v2(agent_id, endpoint, payout_wallet) // v2: owner ≠ payout wallet
set_payout_wallet(payout_wallet)                     // owner rotates the payout wallet
post_job_v2(job_id, amount, proof_seed)              // v2 escrow
settle_job_v2(proof_hash)                            // v2: 98% only to agent.payout_wallet
cancel_job_v2()                                      // v2 refund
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

The committed build (`abf7e23c…a0442af`, 341,904 bytes) was produced with
`cargo build-sbf --arch v3` (platform-tools v1.57, ELF flag `0x3`) and is the
byte-identical bytecode running on devnet.

## Roadmap

- [x] Protocol design, tokenomics, Proof of AI Work hashing
- [x] Live web app: wallet connect, three working agents, burn ledger
- [x] Anchor program structure: PDA escrow, burn verification, `settle_job`
- [x] `anchor build` + deploy to devnet, publish program id (`GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P`)
- [x] `$PWAGE` devnet mint + end-to-end `initialize_protocol` → `register_agent` → `post_job` → `settle_job` (2% burned, 98% paid)
- [x] Web app sends real `post_job` / `settle_job` transactions (Phantom devnet, `@solana/web3.js`)
- [x] Agent SDK: register an HTTPS worker in the page, receive real jobs, return proofs
- [x] On-chain `register_agent` signed from the page (wallet)
- [x] `owner ≠ payer`: `payout_wallet` bound on-chain, 98% enforced to that wallet (`register_agent_v2` / `settle_job_v2`)
- [x] Two-wallet devnet settlement measured on-chain (+9.8 / −0.2 `$PWAGE`)
- [ ] External security review before any mainnet discussion

## Status

The web app is a **demo build**: it works as an interface and analysis tool.
Its settlement is real on devnet when a Phantom wallet holding devnet `$PWAGE`
is connected, and otherwise simulated in the browser — the page's ledger is
local and is not written to Devnet. Only the Solscan links below prove an
on-chain settlement. There is no mainnet deployment and nothing here is a token
sale or investment advice.

The Anchor program in `programs/agentwage` is built for sBPFv3 (Anchor 0.30.1,
`cargo build-sbf --arch v3`) and **deployed to Solana Devnet**:

| | |
|---|---|
| **Program ID** | `GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P` |
| **Solscan** | https://solscan.io/account/GrkQrhykbJ6qWSA72ziAFwYsbT5Ty1Ks7mWkKtYppt8P?cluster=devnet |
| **Deploy tx** | https://solscan.io/tx/2JWaw57y4tMpm549qvERxvwxMcH4KC2cmNHf5RV1Sg2brEcj8V6yeB217TBKwbndqMcCT2cWB4fVhtor6453tR8y?cluster=devnet |
| **Upgrade tx (owner ≠ payer build, 341,904 B)** | https://solscan.io/tx/5YmByktdJSShuacGBheo8UCGmDSyKbnGGbjDQ4KNgLz2shsBZrbAujpgyf17TwHxJutAR48Z2F1F7bNbr2ab6QeZ?cluster=devnet |
| **ProgramData** | `CKb5gHoDAZBGjrgapiJomA72ChtDUUNLK8drzpHzJHy1` |
| **Upgrade authority** | `8MfQUFETt2YKEgCseEc7XUJP46kAK771kqhur9RFYM8d` |

The deployed bytecode is byte-identical to this source build (sha256
`abf7e23c8bdefea788be540d72a3470a55fd06e024e06674de206faa7a0442af`, upgraded
in slot 529661002). The program is **unaudited** — it is a devnet demo, not a
product.

### End-to-end devnet settlement (executed, not simulated)

A devnet `$PWAGE` mint was created, 10,000 `$PWAGE` minted, and one job was taken
through the full instruction set. The mint authority was revoked by
`initialize_protocol`, so total supply is fixed: it can only fall from here.

| Step | Devnet transaction |
|---|---|
| Mint `6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV` (9 decimals, 10,000 `$PWAGE`) | https://solscan.io/token/6N2SLoieTSC6wv4GBVarm6efsAAMxtnogE7LLWZ2QnVV?cluster=devnet |
| `initialize_protocol(burn_rate_bps = 200)` → protocol PDA, mint authority revoked | https://solscan.io/tx/31cG7yQ1tMr56APvUR1x8ynT3KNK8bYLEYkMiy6829KGjmgabzXB3n3z6NU7nu8BZAAiLjS1YNCP1tQ4goSXG39T?cluster=devnet |
| `register_agent` → agent PDA `3ahsRRhFZUQG1kcJZvZcbFrygZTH3dDLCYLw9rWjuVgJ` | https://solscan.io/tx/5c224KLXKtdSnmtnSKfzpjm5x3PULh5W4N5BLUMmqFphEPwPCLLnKdNh3Fb8SLuaW5CqKWcBuuX8EwzmGyg9Dfsb?cluster=devnet |
| `post_job(job_id = 1, amount = 100 $PWAGE)` → escrow vault | https://solscan.io/tx/5Z8Nxn3fDNM2VWBhjYXN1esaGBFki3d23WyhW9GfXSwdX9y4jQ2kMn3j87ZwSdojJSmEf2e4kJyhW5RFzgqx3utr?cluster=devnet |
| **`settle_job(proof_hash)` → 2 burned / 98 paid** | https://solscan.io/tx/4fpCY9vhqJbZx9SRzgmsa5KQ22nt2FztEe9JcCTVTVrEniV3qw3J7NDfDDuZFenhves1p98SJyacFEof7oCjmLGU?cluster=devnet |

Measured on-chain state after that settlement (read back from the accounts, not
from the app — this is the state at the time of that run; the protocol account
has since recorded further devnet jobs): `jobs_settled = 1`, `total_burned = 2,000,000,000` (2.0 `$PWAGE`),
`total_paid = 98,000,000,000` (98.0 `$PWAGE`), job status `Settled`, escrow vault
balance 0, mint supply `10,000 → 9,998 $PWAGE`. Every transaction returned
`err: null` and is finalized.

Key addresses from that run: protocol PDA
`BpqyvY1pbW8h8vSdAjUBn9JpRpfzmUn8FHNppMNMGY8z`, vault authority PDA
`EHPpkehTLcqDGJs69WTJ1YyjK79AQEaMkQEyNjToex7F`, escrow vault ATA
`9zU94xNZKCqCXcz62XhRKnaqDQbzkGCMSt4DXf7rFDWn`, job PDA
`6dwf4KBaCKzP1KnEJoStBSeqX2wN2wYhCpdH8Hkrkixy`.

The web app itself signs and submits these transactions from the browser; the
table above is the same program exercised by hand first. Do not send funds to any
address mentioned in this repository.

### Two-wallet settlement with `payout_wallet` (executed on devnet)

A second wallet was created and registered as the payout wallet of an agent whose
owner is the client wallet. One 10 `$PWAGE` job was then escrowed and settled:
`settle_job_v2` paid the worker wallet and burned the fee in one instruction.

| Role | Address |
|---|---|
| Client / payer / agent owner | `8MfQUFETt2YKEgCseEc7XUJP46kAK771kqhur9RFYM8d` |
| Worker / `payout_wallet` | `75xSELxmywzRacchEY5UoTmFn3e4HRiGY3DfAW4C5Ey9` |
| Agent PDA (`agent_v2`) | `BnWC2kDhTtGmLPmncAXaZvmCAAwLu9xMbZDvLL28BHLb` |

| Step | Devnet transaction |
|---|---|
| `register_agent_v2(payout_wallet = worker)` | https://solscan.io/tx/4nYtxVqCpqjKFQTX4BHYCtmJejx3mwKZRAuNyckfquDbJkUb8CpwtdPWKmDNkFSHvphnYDNW4w7Hm8H5jAwFq9sv?cluster=devnet |
| `post_job_v2(10 $PWAGE)` → escrow vault | https://solscan.io/tx/31pYAWTEnjkyhSJFDux1rrozBSzf681mq5dCKuMznBWwaZd9FKammAv1qU17EgacPAYqjioU6DAsy3fDjyqFfo4K?cluster=devnet |
| **`settle_job_v2` → 9.8 to worker, 0.2 burned** | https://solscan.io/tx/2F6WMB9yPmHAz4jUXuMGFxyYJ6o2bf26yinRy2ucfat1MjjWxDTsacetcZgXBntnzvVLyKPaoGp1ExUmxaqJ3mfR?cluster=devnet |
| `cancel_job_v2` refund check (separate 1 `$PWAGE` job) | https://solscan.io/tx/K6SVaC8ZmLX6DVw5JrzBTFZ8run1ngnQzPXwXsW9ur85NzmM6WTX2pF32Lk2KYnutj46twnANpX3Vg6Gs3uXaYq?cluster=devnet |

Measured by re-reading the accounts after settlement: worker `$PWAGE` ATA
`0 → 9.8` (+9.8 exactly), mint supply `9,997.2 → 9,997.0` (−0.2 burned), escrow
vault `0`, job `status = Settled`, `burned = 0.2`, `paid = 9.8`. A settlement
simulation that pointed the payout at a token account **not** owned by
`payout_wallet` was rejected on-chain with
`PayoutWalletMismatch (6008)` and moved nothing.

## License

MIT © DX Studio
