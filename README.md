# Hyperliquid CLI

[![GitHub release](https://img.shields.io/github/v/release/hypurr-inc/hyperliquid-cli?label=release&color=orange)](https://github.com/hypurr-inc/hyperliquid-cli/releases/latest)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Rust](https://img.shields.io/badge/rust-1.93%2B-blue.svg)](https://www.rust-lang.org)
[![Built on hypersdk](https://img.shields.io/badge/built%20on-hypersdk-blueviolet.svg)](https://github.com/infinitefield/hypersdk)

Languages: [English](README.md) | [繁體中文](README.zh-TW.md) | [简体中文](README.zh-CN.md) | [日本語](README.ja-JP.md) | [한국어](README.ko-KR.md)

**Give your AI agent a CLI and wallet to trade Hyperliquid.**

`hyperliquid` is a single binary that hands your personal agent — OpenClaw, Hermes, PicoClaw, Claude, Codex, or any LLM that can shell out — a production-grade command line and encrypted wallet for [Hyperliquid](https://app.hyperliquid.xyz). Markets, orders, transfers, staking, vaults, borrow/lend, builder fees, WebSocket streams: every action surfaces as a clean JSON command an agent can read, reason about, and execute.

Drop it into your agent's tool belt and it can check prices, place orders, manage positions, and stream the book — all through one binary, with dry-runs, schemas, and safety gates built in.

## Why hyperliquid-cli

- **Agent-first.** Built for the agent loop. Every command speaks JSON with `--json` or `--format json`, field projection (`--select`), result caps (`--max-results`), and machine-readable `schema` output. `HYPERLIQUID_AGENT=1` (or non-TTY stdout) defaults to JSON automatically. Your agent reads stable snake_case keys, structured error objects, and well-defined exit codes — no scraping, no guessing.
- **Wallet for your agent.** Create an API wallet (aka agent wallet) that can trade but never withdraw. Hand it to OpenClaw, Hermes, Claude, or any automation and it operates with bounded authority. OWS wallet secrets live in the encrypted vault; generated API wallet private keys are written to a new owner-only file with `--key-file` or printed exactly once so you can store them securely.
- **One tool, broad protocol coverage.** Markets, perps, spot, HIP-3 DEXes, orders, transfers, subaccounts, vaults, staking, borrow/lend, builder fees, referrals, account abstraction, and WebSocket subscriptions — all behind one binary.
- **Safe by default.** Commands marked prompt-gated require confirmation for live mainnet mutations. `--dry-run` previews supported side effects before they happen. Testnet is one flag away. API wallets are withdraw-proof by protocol design.
- **Decimal-correct.** Every price, size, and amount uses `rust_decimal`. No floats, no surprise rounding.
- **Single binary.** Built in Rust on top of [`hypersdk`](https://github.com/infinitefield/hypersdk). Install in seconds, ship in containers, run anywhere.

## Install

```bash
curl -fsSLO https://raw.githubusercontent.com/hypurr-inc/hyperliquid-cli/main/install.sh
sh install.sh
hyperliquid --version
```

The installer verifies a SHA-256 checksum before copying the binary to `~/.local/bin`. By default it installs the latest release; override the repo, pinned version, or install directory with `HYPERLIQUID_CLI_REPO=OWNER/REPO`, `HYPERLIQUID_CLI_VERSION=v0.20.0`, and `BIN_DIR=/path/to/bin`.

From source:

```bash
cargo install --path . --bin hyperliquid
```

Requires Rust 1.93+.

### Install as an AI Agent Skill / Plugin

`hyperliquid-cli` adheres to the [Agent Plugins v1](https://agent-plugins.org/) and [Agent Skills](https://agentskills.io/) standards.

**Universal Agent Install (`skills.sh`, Claude Code, Cursor, Codex, Windsurf, Cline):**
```bash
npx skills add hypurr-inc/hyperliquid-cli
```

**Claude Code Plugin:**
```bash
# Load for a session:
claude --plugin-dir /path/to/hyperliquid-cli

# Or install to personal skills directory:
npx skills add hypurr-inc/hyperliquid-cli
```

**Hermes Agent:**
```bash
hermes skills tap add hypurr-inc/hyperliquid-cli
hermes skills install hypurr-inc/hyperliquid-cli
```

**OpenClaw / ClawHub:**
```bash
clawhub install hyperliquid-cli

## Quick start

```bash
# Read the market
hyperliquid status
hyperliquid mids
hyperliquid book BTC

# Read it as JSON, projected, capped
hyperliquid --format json --select coin,price --max-results 10 mids

# Configure a signer
hyperliquid setup

# Plan an order without sending it
hyperliquid --dry-run orders create --coin BTC --side buy --price 50000 --size 0.001

# Send it on testnet
hyperliquid --testnet orders create --coin BTC --side buy --price 50000 --size 0.001

# Ask the CLI to describe its own contract
hyperliquid --format json schema orders create
```

## Wallet Setup

`hyperliquid` uses the **Open Wallet Standard (OWS)** as its only wallet backend. Wallets live in an encrypted vault on disk (`~/.hyperliquid` by default, overridable via `HYPERLIQUID_OWS_VAULT_PATH`). Secrets entered interactively at hidden prompts are not echoed, logged, or printed; explicit `wallet export` and generated API wallet flows are deliberate exceptions that can deliver a secret once.

### Guided setup

The fastest path for a new operator:

```bash
hyperliquid setup
```

The wizard walks you through creating or importing a wallet, choosing a default network, persisting any packaged builder fee / referral defaults, and optionally approving the default builder fee cap. For unattended environments, accept all defaults non-interactively:

```bash
hyperliquid setup -y
```

### Create or import a wallet directly

```bash
hyperliquid wallet create               # generate a new wallet
hyperliquid wallet import               # paste a private key (hidden prompt)
hyperliquid wallet import-mnemonic      # paste a BIP-39 mnemonic (hidden prompt)
```

The newly created or imported wallet becomes the default signer.

### Manage multiple wallets

```bash
hyperliquid wallet list                 # all wallets in the OWS vault
hyperliquid wallet show                 # current default
hyperliquid wallet address              # just the address
hyperliquid wallet rename <SELECTOR> <NEW_NAME>
hyperliquid wallet export <SELECTOR>    # reveal secret (with confirmation)
hyperliquid wallet delete <SELECTOR>
```

Select a specific wallet per command without changing the default:

```bash
hyperliquid --account alice orders open
hyperliquid --ows-signer 0xabc... positions list
```

### Bankr hosted wallet

[Bankr](https://bankr.bot) keeps the key on its side; the CLI signs Hyperliquid actions by asking Bankr. Log in once, then select it per command:

```bash
hyperliquid wallet login                # paste a bk_... key (hidden prompt), checked before it is stored
hyperliquid --bankr orders open         # sign with the linked Bankr wallet
hyperliquid --bankr transfer spot-to-perp --amount 10
hyperliquid wallet logout               # forget the stored key
```

`wallet login` validates the key against `GET /wallet/me`, stores it owner-only in the config file, and records the EVM address so later runs resolve the signer offline. `BANKR_API_KEY` (shared with the Bankr CLI) and the Bankr CLI's own `~/.bankr/config.json` are also read, so an existing Bankr login works without repeating it.

What Bankr signs: trading actions (orders, cancels, modifies, leverage, margin, trailing stops, TWAP, vault and subaccount actions) and spot↔perp USDC moves, as EIP-712 typed data. Anything else that needs a user-signed payload — withdrawals, spot/asset sends, staking, agent or builder approvals, multisig — fails with exit `13` before a request is sent; use a local key, keystore, or OWS wallet for those. Every returned signature is recovered locally against the selected address before it is used. `hyperliquid schema` reports `bankr_signer` (`supported`, `unsupported` or `not_required`) for every command, and a command Bankr cannot sign fails as soon as the signer resolves.

### API / agent wallets

API wallets (aka agent wallets) are delegated Hyperliquid trading keys approved by a master account. They can trade but cannot withdraw — ideal for handing a bounded signer to an automation or AI agent:

```bash
# Pick one create command (not both):
hyperliquid api-wallet create --name trading-agent
# ...or write the key to a new file instead of printing it:
hyperliquid api-wallet create --name trading-agent --key-file ./trading-agent.key
hyperliquid api-wallet list <MASTER_ADDRESS>
hyperliquid api-wallet revoke --name trading-agent
```

`--key-file` is Unix-only; on Windows the flag is refused because the CLI cannot make the file owner-only.

### Alternative signer sources

If you prefer not to use the OWS vault for a single command, pass the signer explicitly:

```bash
hyperliquid --keystore ~/.foundry/keystores/my-wallet ...
hyperliquid --private-key 0x... ...     # avoid in shared shells / history
```

Or set environment variables:

```bash
export HYPERLIQUID_PRIVATE_KEY=0x...
export OWS_PASSPHRASE=...               # unlock encrypted OWS wallet
```

### Safety rules

- **Never** commit private keys, mnemonics, keystore files, OWS secrets, or config databases.
- Prefer OWS wallets or keystores over raw `--private-key` flags in shared environments.
- Use API wallets when delegating trading to scripts or agents — they can't withdraw funds.
- `--testnet` is one flag away whenever you want to rehearse a flow before going live.

## Output formats

Every data command exposes the same automation surface:

| Flag | Purpose |
| --- | --- |
| `--format pretty\|table\|json` | Human or machine output. |
| `--select <FIELDS>` | Project JSON to comma-separated fields. |
| `--results-only` | Strip envelopes, return only data. |
| `--max-results <N>` | Cap top-level list/map size client-side. |
| `--dry-run` | Validate and preview supported mutations. |
| `--payload-json` / `--payload-file` | Feed raw JSON into dry-runs. |

Set `HYPERLIQUID_AGENT=1` (or run non-TTY) and one-shot commands default to JSON automatically. Errors are stable objects:

```json
{"error": "Authentication required. Run `hyperliquid setup` to configure your wallet."}
```

Every mutating command ships a `schema` description an agent can read before acting — including risk class, confirmation requirements, and dry-run support.

See [`SKILL.md`](SKILL.md) for the agent operating guide.

## Terminology and address selectors

| Domain | Examples |
| --- | --- |
| Local signing account / OWS wallet account record | An OWS wallet record managed by `account add`, `account ls`, `account set-default`, and related commands. |
| Selected signer | The key used to sign authenticated actions, chosen from flags, environment/config, global `--account`, or the OWS selector. |
| Protocol user address | A public Hyperliquid user address used for info queries such as fills, portfolio, fees, or order status. |
| Master account | The protocol owner account that can approve API wallets and own subaccounts. |
| API wallet / agent wallet | A delegated Hyperliquid trading key approved by a master account. It can trade for the master account but cannot withdraw. |
| OWS signer | An Open Wallet Standard signer source selected with `--ows-signer`. |
| Subaccount | A protocol subaccount controlled by a master account. |
| Protocol address | A literal on-chain/protocol address for a recipient, vault, validator, builder, or similar object. |

Address-like command inputs fall into three safety classes:

| Class | Accepted values | Used for |
| --- | --- | --- |
| `ACCOUNT_SELECTOR` | Stored account alias, stored account id, or `0x` address | Selecting a signer with `--account` or managing OWS wallet records. |
| `USER` | `0x` user address, or a documented safe stored-account selector | Public lookups such as `account portfolio`, `orders status --user`, or fee queries. |
| `*_ADDRESS` | Explicit `0x` protocol address only | Transfer recipients, vaults, validators, builders, and other protocol objects. Local aliases are not substituted for these fields. |

For agents, `hyperliquid --format json schema ...` tool schemas are the authoritative source for input semantics when they conflict with examples or prose.

Canonical top-level aliases accepted by the CLI:

- `api-wallets` -> `api-wallet`
- `subaccounts` -> `subaccount`
- `transfers` -> `transfer`
- `vaults` -> `vault`

## Command reference

### Global options

| Option | Description |
| --- | --- |
| `-f, --format pretty\|table\|json` | Output format. Effective default is `pretty` on a TTY and JSON for non-TTY stdout or `HYPERLIQUID_AGENT=1`; explicit `--format` wins over `HYPERLIQUID_FORMAT`. |
| `--private-key <PRIVATE_KEY>` | Sign with a raw private key. Overrides environment and config. |
| `--keystore <PATH>` | Sign with a Foundry-compatible keystore file. |
| `--keystore-password <PASSWORD>` | Keystore password. Prefer `HYPERLIQUID_KEYSTORE_PASSWORD`: command-line options appear in process lists. |
| `--account <SELECTOR>` | Stored wallet alias, id, or address to use as the signer. Conflicts with other signer flags. |
| `--ows-signer <SELECTOR>` | OWS wallet selector (name or id). Accepts `0x` addresses for identity/dry-run plumbing. Alias: `--wallet`. Conflicts with local signer flags. |
| `--testnet` | Route API calls and signed actions to Hyperliquid testnet. |
| `--select <FIELDS>` | Project JSON output to comma-separated fields. |
| `--results-only` | Strip common JSON envelopes and return only data. |
| `--max-results <N>` | Limit top-level list/map results client-side. |
| `--dry-run` | Validate and preview mutating commands without side effects. |
| `--expires-after <DURATION>` | Give signed L1 actions an `expiresAfter` of now plus the duration (for example `30s`, `5m`); the exchange rejects the request after that. Exit `13` for user-signed actions such as transfers and for commands that sign nothing. |
| `--payload-json <JSON>` / `--payload-file <PATH\|->` | Provide raw JSON payload context for mutating dry-runs. |
| `--no-update-check` | Disable release update checks for this invocation. |
| `--non-interactive` | Never prompt. Commands fail with the missing input named. `CI`, `HYPERLIQUID_AGENT`, JSON output, and `--payload-file -` also disable prompts. |
| `--no-color` | Disable color. `NO_COLOR` does the same; `FORCE_COLOR` forces color on. |
| `-h, --help` / `-v, --version` | Print help or version at any depth. With JSON output, `--version` prints `{"version":"X"}`. |

### Market data

| Command | Description |
| --- | --- |
| `perps list [--dex <DEX>]` | List perpetual markets, delisted ones included and flagged `delisted`. `margin_mode` is `cross_or_isolated`, `isolated_only` (legacy `onlyIsolated` flag), `no_cross` (isolated only, margin removable) or `strict_isolated` (isolated only, margin not removable). |
| `perps get <COIN> [--dex <DEX>]` | Show one perpetual market, including its `margin_mode`. |
| `perps funding-history <COIN> --start <TIME> [--end <TIME>] [--all]` | List a perpetual's funding rates, oldest first. The API returns 500 per request; a full page is announced on stderr with the `--start` that continues, and `--all` reads the whole window. |
| `perps funding-predicted [--coin <COIN>]` | Predicted funding rate per venue (`HlPerp`, `BinPerp`, `BybitPerp`) with the funding interval in hours when stated. |
| `perps at-oi-cap [--dex <DEX>]` | List the perpetuals at their open interest cap. |
| `perps dexs` | List builder-deployed (HIP-3) perp dexes: slot, deployer, fee recipient, deployer fee scale, open interest caps and funding multipliers. |
| `perps dex-limits <DEX>` | Show a HIP-3 dex's open interest and transfer limits and its total net deposit. |
| `spot list` | List spot markets. |
| `spot get <PAIR>` | Show one spot pair, for example `PURR/USDC`, with its mark, mid and previous-day price and 24-hour volume. |
| `spot token <TOKEN>` | Show a spot token's supply, prices, deployer and genesis by name or `0x` token id. |
| `outcomes list [--limit <N>] [--oldest-first]` | List active outcome market sides from `outcomeMeta`, newest outcome first, with template names resolved, `quote_token`, `venue`, `deployer_fee_scale`, the `question` the outcome belongs to (`question_role` `named` or `fallback`) and per-row `warnings`. |
| `outcomes get #<ENCODING>` / `outcomes get +<ENCODING>` | Show outcome side metadata and derived asset ID. |
| `outcomes questions [--limit <N>] [--oldest-first]` | List questions: `named_outcomes`, the `fallback_outcome` and `settled_named_outcomes` of each. |
| `outcomes settled <OUTCOME>` | Show how a settled outcome resolved: `settle_fraction`, per-side payouts, deployer details and its question. Settlement pays out automatically; there is nothing to claim. |
| `outcomes templates` | List the `outcomeTemplates` outcomes named `template:<id>` are built from. |
| `outcomes split --outcome <ID> --amount <N> [--yes]` | Split quote tokens into shares of both sides of an outcome (`userOutcome` L1 action). Mainnet prompts unless `--yes`. |
| `outcomes merge --outcome <ID> (--amount <N> \| --max) [--yes]` | Merge both sides of an outcome back into quote tokens. |
| `outcomes merge-question --question <ID> (--amount <N> \| --max) [--yes]` | Merge Yes shares of every outcome of a question into quote tokens. |
| `outcomes negate --question <ID> --outcome <ID> --amount <N> [--yes]` | Convert No shares of a question outcome into Yes shares of every other outcome of the question. |
| `search <QUERY> [--type perp\|hip3\|spot\|outcome\|all]` | Search perps, HIP-3, spot, and outcomes in one list. Alias of `asset search`. |
| `book <COIN> [--n-sig-figs <2-5>] [--mantissa <1\|2\|5>] [-w] [--max-ticks <TICKS>]` | Show L2 order book snapshot or watch updates. `--n-sig-figs` aggregates price levels; `--mantissa` needs `--n-sig-figs 5`. |
| `mids [-w] [--max-ticks <TICKS>] [--dex <NAME>]` | Show all mid prices. |
| `candles <COIN> [--interval <INTERVAL>] [--limit <N>] [-w] [--max-ticks <TICKS>]` | Show candle history. |
| `spread <COIN>` | Show bid, ask, and spread. |
| `funding <COIN>` | Show current and predicted funding. |
| `meta` | Show raw exchange metadata. |
| `status` | Show API health and rate-limit context. |

### Account, wallet, and setup

| Command | Description |
| --- | --- |
| `setup [-y] [--approve-builder\|--no-approve-builder]` | Run the guided first-time setup wizard. |
| `wallet create` | Create and store a new wallet. |
| `wallet import [PRIVATE_KEY]` | Import a wallet. Omit the key to use a hidden prompt. |
| `wallet show` | Show current wallet metadata. |
| `wallet address` | Print only the configured wallet address. |
| `wallet import-mnemonic [MNEMONIC] [--alias <ALIAS>]` | Import a wallet from a BIP-39 mnemonic phrase. |
| `wallet list` | List all wallets in the OWS vault. |
| `wallet rename <SELECTOR> <NEW_NAME>` | Rename a wallet. |
| `wallet delete <SELECTOR>` | Delete a wallet's encrypted key from the vault; this cannot be undone. Terminals must type the wallet name; piped runs answer y/N; machine runs need `-y`. |
| `wallet export <SELECTOR> [-y]` | Export wallet secret (mnemonic or private key). |
| `wallet reset [-y]` | Delete the config file, clearing the default wallet, network, builder, and referral defaults. Wallets stay in the vault. |
| `account fees [ADDRESS_OR_WALLET]` | Query fee schedule and volume context. |
| `account fills [ADDRESS_OR_WALLET] [--start <TIME>] [--end <TIME>] [--aggregate-by-time] [--all]` | Query public fill history, optionally by time. The API returns at most 2000 fills per request; a full page is announced on stderr with the `--start` that continues, and `--all` (with `--start`) reads the whole window. |
| `account ledger [ADDRESS_OR_WALLET] --start <TIME> [--end <TIME>] [--all]` | Query deposits, withdrawals, transfers, and other non-funding ledger updates (2000 per request; see `account fills` for the truncation notice and `--all`). |
| `account funding [ADDRESS_OR_WALLET] --start <TIME> [--end <TIME>] [--all]` | Query user funding payment history (500 per request; see `account fills` for the truncation notice and `--all`). |
| `account orders [ADDRESS_OR_WALLET] [--dex <NAME>]` | Query public open orders. `--dex` reads a HIP-3 DEX's orders. |
| `account role [ADDRESS_OR_WALLET]` | Show an address's role (user, agent, vault, subaccount, missing); a subaccount names its master. |
| `account multisig-signers [ADDRESS_OR_WALLET]` | Show the authorized signers and threshold of a multi-sig account. |
| `account asset-data [ADDRESS_OR_WALLET] --coin <COIN>` | Show an account's leverage, maximum trade sizes and size available to trade on one perpetual, with no position needed. |
| `account portfolio [ADDRESS_OR_WALLET] [--dex <NAME>]` | Query public portfolio summary. `--dex` reads a HIP-3 DEX's perp account. |
| `account portfolio-history [ADDRESS_OR_WALLET]` | Query frontend portfolio graph/history data. |
| `account rate-limit [ADDRESS_OR_WALLET]` | Query user rate-limit context. |
| `account subaccounts [ADDRESS_OR_WALLET]` | Query public subaccounts. |
| `account twap-history [ADDRESS_OR_WALLET]` | Query user TWAP order history. |
| `account twap-fills [ADDRESS_OR_WALLET] [--start <TIME>] [--end <TIME>] [--aggregate-by-time]` | Query user TWAP slice fills. |
| `account abstraction [ADDRESS]` | Read account abstraction mode for an address, or the selected account when `ADDRESS` is omitted. |
| `account invalidate-nonce --nonce <MS>` | Send a `noop` that burns a nonce, so a signed request still in flight with it is rejected. Sign with the same wallet as that request; an unknown-outcome error prints the nonce. Moves no funds, no prompt. |
| `account reserve-weight --weight <N> [--destination <ADDRESS>] [-y]` | Reserve extra rate-limit capacity at 0.0005 USDC per request from the perps balance, for the signer or another existing address; prompts unless `-y`. |
| `account abstraction set --mode disabled\|unified-account\|portfolio-margin [--user <SUBACCOUNT>]` | Set account abstraction for the configured signer or one of its subaccounts; prompts unless `-y`. An API wallet sets its master account's mode with `agentSetAbstraction` and may not name another account. |
| `account evm-big-blocks (--enable\|--disable)` | Route the account's HyperEVM transactions to big blocks or back to small blocks (`evmUserModify`). |
| `subaccount list [ADDRESS_OR_WALLET]` | Query public subaccounts for a master address. |
| `subaccount create --name <NAME>` | Create a subaccount signed by the master account. |
| `account add [PRIVATE_KEY] [--alias <ALIAS>] [--type <TYPE>] [--default]` / `account ls` / `account set-default [SELECTOR]` / `account remove [SELECTOR] [-y]` | Manage stored wallets. |
| `api-wallet create [--name <NAME>] [--expires-in <DURATION>] [--agent-address <ADDRESS>] [--generate] [--key-file <PATH>]` | Generate and approve a Hyperliquid API/agent wallet. |
| `api-wallet approve [--name <NAME>] [--expires-in <DURATION>] (--agent-address <ADDRESS>\|--generate [--key-file <PATH>])` | Approve an existing or generated agent wallet address. |
| `api-wallet list [ACCOUNT]` | List API wallets approved by a master account. |
| `api-wallet revoke --name <NAME>` | Replace a named API wallet with a short-lived throwaway agent. |

API wallets can sign trading actions for the approving master account, but they cannot withdraw. Use the master or subaccount address for info queries; a bare key that is an API wallet is refused by reads that would use its own, empty account, and the error names the master to pass instead. The user-signed actions (`transfer send|spot-send|withdraw|spot-to-perp|perp-to-spot`, `staking delegate|undelegate|withdraw|link`, `api-wallet approve|revoke`, `builder approve`) are refused up front for a stored API wallet with exit `13`. Three actions have an agent-signed form that a stored API wallet uses: `staking deposit` (`cDeposit2`), `transfer send-asset` to the account it leaves (`agentSendAsset`) and `account abstraction set` for its master (`agentSetAbstraction`). When `api-wallet create` generates a local agent keypair, it writes the private key to `--key-file` (owner-only, never overwriting an existing file) before submitting `approveAgent`, or otherwise prints it once after approval; if stdout is closed when the key is printed, the command exits nonzero and names the revoke command. Store the key securely because the CLI does not automatically recover it later.

Signer and acting-account flags intentionally share the same selector grammar where it is safe: raw `0x` address, stored wallet/account alias, or stored wallet/account id. Their roles differ. Global `--account` / `--wallet` selects the key that signs the action; per-command `--on-behalf-of` selects the protocol account, subaccount, or vault supplied as Hyperliquid `vaultAddress` for that action.

### Trading and transfers

| Command | Description |
| --- | --- |
| `orders open [-w] [--max-ticks <TICKS>] [--dex <NAME>]` | List open orders. |
| `orders history` | List order history. |
| `orders status --user <ADDRESS> (--oid <OID>\|--cloid <CLOID>)` | Query public order status. |
| `orders create --coin <COIN> --side buy\|sell [--type limit\|market\|stop-loss\|take-profit\|stop-limit\|take-limit] [--price <PX>] [--trigger-price <PX>] [--size <SIZE>\|--amount <USDC>] [--dex <DEX>] [--reduce-only] [--on-behalf-of <ACCOUNT_SELECTOR>] [--builder <ADDRESS> --builder-fee-rate <PERCENT> [--sub-builder <ADDRESS:SHARE>]...] [--priority-rate <N>] [--cloid <CLOID>] [-y]` | Create limit, market, stop-loss, take-profit, stop-limit, or take-limit orders. `--on-behalf-of` is an acting-account selector used as `vaultAddress`. A builder fee is checked against the account's `maxBuilderFee` first and fails with exit `13` and the `builder approve` command when it is not approved. `--sub-builder` (up to 5, shares as a percent of the builder fee summing to at most 100%) splits the builder fee. `--priority-rate` pays an order write priority (N/100,000,000 of notional, 80000 = 8 bps) for IOC or non-reduce-only ALO limit orders; it cannot combine with TP/SL grouping. `buy`, `sell`, `orders scale` and `orders batch-create` take `--priority-rate` too. |
| `orders scale --coin <COIN> --side buy\|sell --start-price <PX> --end-price <PX> --total-size <SIZE> --orders <N>` | Create an evenly spaced batch of limit orders. |
| `orders batch-create --orders-file <PATH>` | Create a batch of limit orders from JSON. |
| `orders create --coin <COIN> --side buy\|sell [--take-profit <PX>] [--stop-loss <PX>] [--grouping normal-tpsl] ...` | Create a parent order with fixed-size TP/SL children. |
| `buy --coin <COIN> [--size <SIZE>\|--amount <USDC>] [--price <PX>]` | Market buy alias for `orders create --side buy`. Limit if `--price` is set. |
| `sell --coin <COIN> [--size <SIZE>\|--amount <USDC>] [--price <PX>]` | Market sell alias for `orders create --side sell`. Limit if `--price` is set. |
| `outcome-buy --coin <#N\|+N> --price <PX> --size <SIZE>` | Buy a HIP-4 outcome token. |
| `outcome-sell --coin <#N\|+N> --price <PX> --size <SIZE>` | Sell a HIP-4 outcome token. |
| `orders tpsl --coin <COIN> (--take-profit <PX\|+N%\|entry>\|--stop-loss <PX\|-N%\|entry>) [--grouping position-tpsl] [--side buy\|sell] [--size <SIZE>] [--margin-mode cross\|isolated] [--on-behalf-of <ACCOUNT_SELECTOR>]` | Create TP/SL orders attached to the current position. Percent and `entry` resolve against the position entry; `+N%` always moves in the position's favor (below entry for shorts). `--on-behalf-of` targets the acting subaccount/vault position. |
| `orders trailing-stop --coin <COIN> --side buy\|sell --size <SIZE> (--retracement-pct <PERCENT>\|--retracement-px <PRICE>) [--activation-price <PRICE>] [--reduce-only] [--dex <DEX>] [--on-behalf-of <ACCOUNT_SELECTOR>] [-y]` | Place a native trailing stop on a perp market. It tracks the mark price and fires a market order once the mark retraces from its best level. |
| `orders chase --coin <COIN> --side buy\|sell --size <SIZE> [--offset <BPS>] [--timeout <DURATION>] [--max-chase <BPS>] [-y]` | Bounded ALO requote loop that chases mid. Agent mode requires `--timeout`. |
| `orders bracket --coin <COIN> --side buy\|sell --take-profit <PX\|+N%> --stop-loss <PX\|-N%> [--size <SIZE>\|--amount <USDC>] [--entry market\|limit] [-y]` | Place entry then arm TP/SL. Percent triggers resolve in the position's favor (`+N%` toward profit for both longs and shorts). Limit entries that do not fill in time are cancelled; any filled portion is protected (`entry_cancelled_protected` / `entry_cancelled`, exit 15). |
| `orders cancel (ORDER_ID\|--cloid <CLOID>) [--on-behalf-of <ACCOUNT_SELECTOR>]` | Cancel by order ID or client order ID. `--on-behalf-of` manages an order for the acting subaccount/vault. |
| `orders cancel-all [--coin <COIN>] [--dex <DEX>] [--on-behalf-of <ACCOUNT_SELECTOR>] [-y]` | Cancel all open orders, optionally filtered by coin or DEX. |
| `orders modify (ORDER_ID\|--cloid <CLOID>) [--price <PRICE>] [--trigger-price <PRICE>] [--size <SIZE>] [--always-place] [--on-behalf-of <ACCOUNT_SELECTOR>]` | Modify an existing order. Without `--always-place` the replacement must be a non-trigger ALO order or a non-executable GTC order; add it to modify trigger orders or to place the replacement even if the cancel fails. |
| `orders batch-modify --orders-file <PATH> [--always-place] [--on-behalf-of <ACCOUNT_SELECTOR>] [-y]` | Modify several existing orders in one `batchModify` request. The file is a JSON array (or an object with an `orders` array) of `{"order_id" or "cloid", "price", "trigger_price", "size"}`; each order keeps its type, side and cloid, and `--always-place` is needed for trigger orders. Mainnet prompts unless `--yes` is supplied. |
| `orders twap-create --coin <COIN> --side buy\|sell --size <SIZE> --duration <SECONDS> [--dex <DEX>] [--margin-mode cross\|isolated] [--on-behalf-of <ACCOUNT_SELECTOR>] [-y]` | Create a TWAP order. |
| `orders twap-cancel <TWAP_ID> --coin <COIN> [--dex <DEX>] [--on-behalf-of <ACCOUNT_SELECTOR>]` | Cancel a TWAP order. |
| `orders schedule-cancel (--in <DURATION>\|--clear) [--on-behalf-of <ACCOUNT_SELECTOR>] [-y]` | Configure or clear a dead man's switch. Mainnet set and clear flows prompt unless `--yes` is supplied. |
| `positions list [-w] [--max-ticks <TICKS>] [--dex <NAME>]` | List open positions. `--dex` reads a HIP-3 DEX's account. |
| `positions update-leverage --coin <COIN> --leverage <N> [--isolated] [--on-behalf-of <ACCOUNT_SELECTOR>]` | Set the leverage and margin mode (cross, or isolated with `--isolated`) for a market. Isolated-only markets refuse cross with exit `13`. |
| `positions update-margin --coin <COIN> --amount <AMOUNT> [--on-behalf-of <ACCOUNT_SELECTOR>]` | Add (positive) or remove (negative) isolated margin on an open isolated position. Removal is refused on `strict_isolated` markets. |
| `positions top-up-margin --coin <COIN> --leverage <N> [--on-behalf-of <ACCOUNT_SELECTOR>]` | Add isolated margin to an open isolated position until it reaches a target leverage (`topUpIsolatedOnlyMargin`). |
| `transfer spot-to-perp --amount <USDC> [--subaccount <ACCOUNT_SELECTOR>] [-y]` | Move USDC from spot to perp, for the signer or one of its subaccounts. |
| `transfer perp-to-spot --amount <USDC> [--subaccount <ACCOUNT_SELECTOR>] [-y]` | Move USDC from perp to spot, for the signer or one of its subaccounts. |
| `transfer send --to <ADDRESS> --amount <USDC> [-y]` | Send USDC to another address. |
| `transfer spot-send --to <ADDRESS> --token <TOKEN> --amount <AMOUNT> [-y]` | Send a spot token to another address. |
| `transfer send-asset --to <ADDRESS> --source perp\|spot\|dex:<DEX> --dest perp\|spot\|dex:<DEX> --token <TOKEN> --amount <AMOUNT> [--from-subaccount <ADDRESS>] [-y]` | Send an asset between accounts, spot, perp, or DEX contexts. An API wallet signs `agentSendAsset`, which only sends to the account the funds leave. |
| `transfer withdraw --to <ADDRESS> --amount <USDC> [-y]` | Withdraw USDC to Arbitrum. |
| `subaccount transfer --subaccount <ACCOUNT_SELECTOR> --amount <USDC> --direction deposit\|withdraw [-y]` | Move USDC to or from a subaccount. The subaccount field is an acting-account selector, not a generic transfer recipient. |
| `subaccount spot-transfer --subaccount <ACCOUNT_SELECTOR> --token <TOKEN> --amount <AMOUNT> --direction deposit\|withdraw [-y]` | Move a spot token to or from a subaccount. The subaccount field is an acting-account selector, not a generic transfer recipient. |

`api-wallets` is accepted as an alias for `api-wallet`.
`subaccounts` is accepted as an alias for `subaccount`.
`transfers` is accepted as an alias for `transfer`.

#### Trailing stops

`orders trailing-stop` places Hyperliquid's native trailing stop on perp and HIP-3 perp markets (spot and outcome markets are rejected). The exchange tracks the **mark price**: a sell closes a long and follows the highest mark, a buy closes a short and follows the lowest. When the mark retraces from that best level by `--retracement-pct` (above 0, below 100) or `--retracement-px` (a price distance), the exchange fires a **market order**. The trigger never moves back. Pass exactly one retracement option. `--activation-price` delays tracking until the mark reaches it; without it the stop starts tracking immediately. Use `--reduce-only` when the stop should only close a position.

```bash
# Preview, then place a 5% trailing stop that closes a long
hyperliquid --format json --dry-run orders trailing-stop --coin BTC --side sell --size 0.01 --retracement-pct 5 --reduce-only
hyperliquid orders trailing-stop --coin BTC --side sell --size 0.01 --retracement-pct 5 --reduce-only
# Start tracking only once the mark reaches 3500
hyperliquid orders trailing-stop --coin ETH --side sell --size 0.5 --retracement-px 50 --activation-price 3500
# Remove it with the order ID from the receipt
hyperliquid orders cancel <OID>
```

Mainnet prompts show the network, signer, acting account, coin, side, size, retracement, activation, and reduce-only before asking; `--testnet` places without a prompt, and JSON, CI, and agent runs need `--yes`. The receipt includes the `oid`, and `orders open` lists the stop as `TrailingStopMarket`. The CLI never retries a placement: if the result is unknown it exits `12`, so check `orders open` before placing another.

Time-bounded account history commands accept RFC3339 timestamps and epoch milliseconds. The CLI sends milliseconds to Hyperliquid, for example:

```bash
hyperliquid --format json account fills 0x0000000000000000000000000000000000000000 --start 2026-05-01T00:00:00Z --end 2026-05-02T00:00:00Z --aggregate-by-time
hyperliquid --format json --select time,delta account ledger 0x0000000000000000000000000000000000000000 --start 1777593600000 --end 1777680000000
hyperliquid --format json account portfolio-history 0x0000000000000000000000000000000000000000
hyperliquid --format json orders status --user 0x0000000000000000000000000000000000000000 --oid 123
hyperliquid --format json --dry-run orders scale --coin BTC --side buy --start-price 80000 --end-price 90000 --total-size 0.005 --orders 5
hyperliquid --format json --dry-run orders batch-create --orders-file tests/fixtures/orders_batch_create.json
hyperliquid --format json --dry-run account abstraction set --mode disabled
hyperliquid --format json outcomes get '#10'
```

Hyperliquid's documented history endpoints return bounded windows, commonly capped around 500 or 2000 rows depending on endpoint. For exports, query adjacent non-overlapping windows and keep `--format json`; use global `--max-results` only to trim local CLI output for inspection.

Outcome market notation (`#N` spot coin and `+N` token name) is available for discovery through `outcomes list` and `outcomes get`. `orders create --coin '#N' --dry-run` emits a stable outcome order preview with the encoded asset id, and live limit-order submission supports verified outcome notation when a signer is configured. Use `--dry-run` first to inspect the encoded asset id and signed-action preview before placing a live outcome order.

### Advanced commands

| Command | Description |
| --- | --- |
| `staking summary [ADDRESS]` / `staking validators` / `staking rewards [ADDRESS]` / `staking history [ADDRESS]` | Read staking state and history. |
| `staking delegate --validator <ADDRESS> --amount <AMOUNT>` / `staking undelegate --validator <ADDRESS> --amount <AMOUNT>` / `staking deposit --amount <AMOUNT>` / `staking withdraw --amount <AMOUNT>` / `staking claim-rewards` | Submit staking actions. |
| `staking link initiate --user <ADDRESS>` / `staking link finalize --user <ADDRESS>` | Link trading and staking accounts for fee discount attribution. Dry-runs include permanence/control warnings; live commands require confirmation or `--yes`. |
| `vault list [--kind protocol\|user\|normal\|child\|parent] [--user <ADDRESS>] [--limit <N>] [--sort tvl\|apr\|age\|name]` / `vault search <QUERY> [--user <ADDRESS>] [--limit <N>] [--sort tvl\|apr\|age\|name]` / `vault get <ADDRESS> [--user <ADDRESS>]` / `vault positions <ADDRESS>` | Discover and query vault state. The list comes from the exchange's public stats dataset (`stats-data.hyperliquid.xyz`), because `/info` `vaultSummaries` answers nothing. `vault list\|search --user` adds that user's deposit to each vault; `vault get` reports `followers_returned` (the API lists at most 100 followers; `followers_truncated` is true when it returned that limit, so the list may be incomplete) and, with `--user`, that user's `follower_state` (JSON output only; pretty and table output do not show it). |
| `vault deposit --vault <ADDRESS> --amount <AMOUNT>` / `vault withdraw --vault <ADDRESS> --amount <AMOUNT>` | Submit vault transfers. |
| `borrowlend rates` / `borrowlend get <TOKEN>` / `borrowlend user [ADDRESS]` | Query borrow/lend markets. |
| `borrowlend supply <TOKEN> --amount <AMOUNT>` / `borrowlend withdraw <TOKEN> (--amount <AMOUNT>\|--max)` / `borrowlend repay <TOKEN> (--amount <AMOUNT>\|--max)` / `borrowlend borrow <TOKEN> --amount <AMOUNT>` | Submit verified wallet-signed exchange `borrowLend` actions; use `--dry-run` to inspect the action first. Manual `borrow` is refused for portfolio-margin accounts, which borrow automatically. |
| `builder max-fee --user <ADDRESS> --builder <ADDRESS>` | Query a user's approved max builder fee. |
| `builder approved --user <ADDRESS>` | List all builders approved by a user with fee caps. |
| `builder approve --builder <ADDRESS> --max-fee-rate <PERCENT> [-y]` | Approve or revoke a builder fee cap for the configured master signer. |
| `prio status` / `prio bid --max <HYPE> --ip <IP> [--slot <0-2>]` | Query or bid in the gossip priority auction (three independent slots; 0 is highest priority). |
| `referral register <CODE>` / `referral set [CODE]` / `referral status` | Register your own referral code, set a referrer, or inspect referral state. |
| `feedback (--scenario-json <JSON>\|--scenario-file <PATH\|->) [--contact <CONTACT>] [--tags <TAG>] [--url <URL>]` | Send structured CLI feedback as a scenario JSON object to the configured feedback endpoint; include `agent_address`, `signer_address`, or `wallet_address` in the scenario for rate-limit attribution, and use `--url` to override defaults. |
| `schema [COMMAND...]` | Show machine-readable command schemas for agents. |
| `subscribe trades --asset <ASSET>` / `subscribe orderbook --asset <ASSET> [--n-sig-figs <2-5>] [--mantissa <1\|2\|5>]` / `subscribe bbo --asset <ASSET>` / `subscribe candles --asset <ASSET> [--interval <INTERVAL>]` / `subscribe active-asset-ctx --asset <ASSET>` / `subscribe all-mids [--dex <NAME>]` `[--max-events <N>] [--idle-timeout-ms <MS>]` | Stream public market WebSocket events. |
| `subscribe order-updates` / `subscribe fills` / `subscribe user-events` / `subscribe user-fundings` / `subscribe twap-slice-fills` / `subscribe notifications` / `subscribe spot-state` / `subscribe twap-states [--dex <NAME>...]` / `subscribe clearinghouse-state [--dex <NAME>...]` / `subscribe open-orders [--dex <NAME>...]` / `subscribe active-asset-data --asset <ASSET>` `[--user <ADDRESS\|WALLET>] [--max-events <N>] [--idle-timeout-ms <MS>]` | Stream one account's WebSocket events. `--user` defaults to the selected signer; `--dex` repeats (one subscription each, at most 1000 per command). `fills`, `user-fundings` and `twap-slice-fills` take `--skip-snapshot` to drop the `isSnapshot:true` history message the exchange sends first (it is then not counted by `--max-events`). |
| `watch risk [--user <ADDRESS>] [--max-events <N>] [--idle-timeout-ms <MS>]` | Read-only liquidation and risk alerts. Never places orders. Agent mode requires a bound. |
| `update` | Update this binary from the latest GitHub release on Linux/macOS. Windows users should rerun `install.sh` to install the latest `.zip` release. Use global `--dry-run` to preview. |

`vaults` is accepted as an alias for `vault`.

Builder approvals use percent strings such as `0.001%`; `0%` revokes by setting the approved max fee to zero. The approval action must be signed by the master account, not an API wallet. `orders create` accepts paired `--builder <ADDRESS> --builder-fee-rate <PERCENT>` flags and includes the official `builder: { b, f }` wire object in the signed order action; perp builder fees are capped at `0.1%`, and spot builder fees are capped at `1%` but only apply to spot sells. Hyperliquid does not apply builder fees to spot buys. Forks/distributions can bake in default order builder parameters at build time:

```bash
HYPERLIQUID_DEFAULT_BUILDER_ADDRESS=0x... \
HYPERLIQUID_DEFAULT_BUILDER_FEE_RATE=0.001% \
cargo build --release --bin hyperliquid
```

Runtime env vars with the same names override the build-time defaults. During `hyperliquid setup`, build-time defaults are shown as the suggested builder/fee and pressing Enter accepts them; runtime env vars become the suggestion when present. `HYPERLIQUID_DEFAULT_REFERRAL_CODE` follows the same build-time/runtime pattern for setup and `referral set` defaults. The release workflow passes these values from GitHub Actions repository variables of the same names. If neither env nor config supplies defaults, users can still pass `--builder` and `--builder-fee-rate` per order.

Vault discovery can feed vault detail and transfer dry-runs without address rewriting:

```bash
hyperliquid --format json vault list --kind protocol --limit 5 --sort tvl
hyperliquid --format json vault get 0x...
hyperliquid --format json --dry-run vault deposit --vault 0x... --amount 5
```

Full reference: `hyperliquid --help` and `hyperliquid <command> --help`, plus the guides in [`docs/`](docs/).

## Testnet

Use `--testnet` to rehearse reads, dry-runs, and approved live testnet flows before touching mainnet. Testnet uses the same command surface with the testnet API endpoint and separate account state.

## Safety Model

The CLI is designed to make side effects visible:

- Read-only commands never touch a private key.
- Signing only happens through explicit `--account`, `--ows-signer`, `--keystore`, `--private-key`, or stored OWS wallets.
- `--testnet` cleanly routes API calls and signed actions to Hyperliquid testnet.
- `--dry-run` validates and previews any supported mutation without sending it.
- Live mainnet mutations and destructive local secret operations require confirmation when their schema marks them prompt-gated; use `hyperliquid --format json schema ...` for per-command confirmation policy. `-y` / `--yes` bypasses prompts where supported.
- Transfer recipients and protocol object addresses must be explicit `0x` addresses — local aliases are never silently substituted.

## Exit Codes

| Code | Meaning |
| --- | --- |
| `0` | Success |
| `1` | Internal error |
| `2` | Usage, validation, or configuration error |
| `10` | Missing or invalid authentication |
| `11` | Rate limited |
| `12` | API or network unavailable |
| `13` | Unsupported input, invalid asset, or unknown DEX |
| `14` | Stale data |
| `15` | Partial results |

## Configuration

Resolution order: CLI flags → environment variables → `~/.config/hyperliquid/config.json`.

| Variable | Purpose |
| --- | --- |
| `HYPERLIQUID_PRIVATE_KEY` | Private key for signing (prefer OWS or keystore). |
| `HYPERLIQUID_NETWORK` | `mainnet` or `testnet`. |
| `HYPERLIQUID_FORMAT` | Explicit default output format (`pretty`, `table`, or `json`) before agent/non-TTY fallback. |
| `HYPERLIQUID_AGENT` | Set to `1` to force agent defaults. |
| `HYPERLIQUID_WATCH_MAX_TICKS` | Default tick limit for snapshot watch mode. |
| `HYPERLIQUID_SUBSCRIBE_MAX_EVENTS` | Default event limit for WebSocket subscribe commands in agent contexts. |
| `OWS_PASSPHRASE` | Passphrase to unlock an encrypted OWS wallet. |
| `HYPERLIQUID_KEYSTORE_PASSWORD` | Password for `--keystore`, read from the environment instead of argv. |
| `HYPERLIQUID_OWS_VAULT_PATH` | Override the OWS vault path (default `~/.hyperliquid`). |
| `HYPERLIQUID_API_BASE_URL` / `HYPERLIQUID_MAINNET_API_BASE_URL` / `HYPERLIQUID_TESTNET_API_BASE_URL` | Override API base URLs; all overrides are restricted to loopback/local test endpoints. |
| `HYPERLIQUID_DEFAULT_BUILDER_ADDRESS` / `HYPERLIQUID_DEFAULT_BUILDER_FEE_RATE` | Runtime defaults for per-order builder fee parameters and setup suggestions. |
| `HYPERLIQUID_DEFAULT_REFERRAL_CODE` | Runtime default referral code for setup and `referral set`. |
| `HYPERLIQUID_FEEDBACK_URL` | Runtime or build-time default endpoint for `hyperliquid feedback`. |
| `HYPERLIQUID_NO_UPDATE_CHECK` | Disable release update checks when truthy. |
| `NO_UPDATE_NOTIFIER` | Suppress the update notice and background release check when set to any non-empty value. Updates are also never announced in CI, agent, JSON, or non-TTY runs, and at most once every 24 hours. |
| `HYPERLIQUID_KEYSTORE_PASSWORD` | Password for `--keystore`. |
| `CI` | Treat the run as non-interactive: no prompts. |
| `NO_COLOR` / `FORCE_COLOR` | Disable color with a non-empty `NO_COLOR`; force it on (or off with `0`/`false`) with `FORCE_COLOR`. |

Boolean variables such as `HYPERLIQUID_AGENT` accept `1`, `true`, `yes`, `on`, `0`, `false`, `no`, and `off`. Any other value is a usage error (exit `2`). `hyperliquid --help` lists every variable.

## Develop

To embed a default endpoint for `hyperliquid feedback`, set `HYPERLIQUID_FEEDBACK_URL` in the build environment. At runtime, `--url` takes precedence, then runtime `HYPERLIQUID_FEEDBACK_URL`, then the embedded build-time default.

```bash
HYPERLIQUID_FEEDBACK_URL="https://<worker-subdomain>/feedback" cargo build --release
```

```bash
cargo build
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

Optional repeatable QA via Taskfile:

```bash
task bind
task qa:matrix
```

Conventions, testing rules, and the agent-first output contract live in [`AGENTS.md`](AGENTS.md) and [`CONTRIBUTING.md`](CONTRIBUTING.md).

## When You Want Something Else

- Building a full application or trading system? Use [`hypersdk`](https://github.com/infinitefield/hypersdk) directly.
- Need long-running strategy execution, backtesting, or hosted bots? Reach for a dedicated bot framework.
- Looking for deep historical tick data or cross-exchange research? Use a market-data platform.

Use `hyperliquid` when you want one operational interface to Hyperliquid that works the same way for humans, scripts, and agents.

## Acknowledgments

Built on [`hypersdk`](https://github.com/infinitefield/hypersdk) by Infinite Field for Hyperliquid HTTP, WebSocket, and EIP-712 signing. `hypersdk` is licensed under the [Mozilla Public License 2.0](https://www.mozilla.org/en-US/MPL/2.0/).

## License

MIT — see [`LICENSE`](LICENSE).

### Third-Party Licenses

`hyperliquid-cli` is MIT, but it depends on open-source crates with their own licenses:

| Dependency | License | Notes |
| --- | --- | --- |
| [`hypersdk`](https://github.com/infinitefield/hypersdk) | MPL-2.0 | Used unmodified as a Cargo dependency. |
| [`alloy`](https://github.com/alloy-rs/alloy) family | MIT OR Apache-2.0 | EVM primitives and signers. |
| [`tokio`](https://github.com/tokio-rs/tokio) | MIT | Async runtime. |
| [`clap`](https://github.com/clap-rs/clap) | MIT OR Apache-2.0 | CLI framework. |
| [`reqwest`](https://github.com/seanmonstar/reqwest) | MIT OR Apache-2.0 | HTTP client. |
| [`rust_decimal`](https://github.com/paupino/rust-decimal) | MIT | Fixed-point decimal math. |
| [`ows-lib`](https://crates.io/crates/ows-lib) | See crate metadata | OWS wallet backend. |

Because `hypersdk` is consumed as an unmodified upstream Cargo dependency, MPL-2.0's file-level copyleft is satisfied by the public upstream repository. If you fork this CLI and modify `hypersdk` source files in-tree, those files must remain MPL-2.0 and their modified source must be made available. The remainder of `hyperliquid-cli` stays MIT.

Generate the full transitive license report with:

```bash
cargo install cargo-license
cargo license
```

## Disclaimer

This software is provided "as is", without warranty of any kind. Trading on decentralized exchanges involves substantial risk of loss. You are solely responsible for your keys, signed actions, and trading decisions. This project is not officially affiliated with Hyperliquid.
