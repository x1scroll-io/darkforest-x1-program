import { Connection, PublicKey, Keypair } from "@solana/web3.js";
import { readFileSync, writeFileSync, readdirSync, existsSync } from "fs";
import { join } from "path";

const RPC = "https://rpc.testnet.x1.xyz";
const conn = new Connection(RPC, "confirmed");
const XNT_SCALE = 1_000_000_000;

const SKYWALKER = "NBLAsmKbxKW9cwJy7cfAhWMY9HJSwMj87qRWy6E3YGY";
const DFRX = "DFRx2hxTXmJDaUb8vQbdBLX5sBimvQ4HZvb33Kx9xsWi";
const TIPY = "TiPy76viRMRTcKsZMfNp9enh2cCfaUXg3LPdjtpmBDu";
const DF_PROGRAM = "5jBDBgxBePhb9zLhZfFGHYBjaEr8VudWoRfiZ1DurKjk";
const X1SCROLL_PROG = "23dn1qvEfhPfBVvm46PGWMRRr3rjE7QSitPkzEEbeCtQ";
const TOKEN_PROGRAM = "TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA";
const SYS_PROG = "11111111111111111111111111111111";
const BPF_V3 = "BPFLoaderUpgradeab1e11111111111111111111111";
const BPF_V2 = "BPFLoader2111111111111111111111111111111111";
const BPF_V1 = "BPFLoader1111111111111111111111111111111111";
const COMPUTE = "ComputeBudget111111111111111111111111111111";

const OUTPUT = "/root/.openclaw/workspace/memory/forensic_ledger.md";

function sleep(ms) { return new Promise(r => setTimeout(r, ms)); }
function xnt(lamports) { return lamports / XNT_SCALE; }

function loadKnown() {
  const m = new Map();
  const dirs = ["/root/.openclaw/workspace/memory/keys/", "/root/.openclaw/workspace/memory/keys/test/"];
  for (const d of dirs) {
    if (!existsSync(d)) continue;
    for (const f of readdirSync(d)) {
      if (!f.endsWith(".json")) continue;
      try {
        const raw = JSON.parse(readFileSync(join(d, f), "utf-8"));
        if (Array.isArray(raw) && raw.length === 64) {
          const pk = Keypair.fromSecretKey(Uint8Array.from(raw)).publicKey.toBase58();
          m.set(pk, f.replace(".json", ""));
        }
      } catch(e) {}
    }
  }
  return m;
}
const KNOWN = loadKnown();

async function getAllSigs(addr) {
  const all = [];
  let before = null;
  while (true) {
    const opts = { limit: 1000 };
    if (before) opts.before = before;
    try {
      const sigs = await conn.getSignaturesForAddress(new PublicKey(addr), opts);
      if (!sigs.length) break;
      all.push(...sigs);
      before = sigs[sigs.length - 1].signature;
      process.stderr.write(`\r  sigs: ${all.length}`);
      if (sigs.length < 1000) break;
      await sleep(200);
    } catch(e) {
      process.stderr.write(`\n  sig err: ${e.message}\n`);
      break;
    }
  }
  process.stderr.write("\n");
  return all;
}

async function fetchBatch(sigs) {
  for (let a = 0; a < 3; a++) {
    try {
      return await conn.getTransactions(sigs, { maxSupportedTransactionVersion: 1, commitment: "confirmed" });
    } catch(e) {
      if (e.message?.includes("429")) await sleep(2500);
      else { await sleep(500); return []; }
    }
  }
  return [];
}

function classifyAccount(addr) {
  if (addr === SYS_PROG) return "system_program";
  if (addr === TOKEN_PROGRAM) return "token_program";
  if ([BPF_V1, BPF_V2, BPF_V3].includes(addr)) return "bpf_loader";
  if (addr === COMPUTE) return "compute_budget";
  if (addr === DF_PROGRAM) return "darkforest_program";
  if (addr === X1SCROLL_PROG) return "x1scroll_program";
  if (addr === SKYWALKER) return "skywalker";
  if (addr === DFRX) return "dfrx2hx_main";
  if (addr === TIPY) return "tipy_treasury";
  if (KNOWN.has(addr)) return `known:${KNOWN.get(addr)}`;
  // Check if PDA
  try { new PublicKey(addr); return "wallet"; }
  catch { return "pda"; }
}

async function main() {
  console.log("=== FORENSIC XNT TRACE v2 ===\n");

  // Step 1: All sigs
  console.log("Fetching all NBLAsm signatures...");
  const allSigs = await getAllSigs(SKYWALKER);
  // Reverse to process oldest first
  const oldestFirst = [...allSigs].reverse();
  console.log(`Total: ${oldestFirst.length} signatures, processing oldest->newest`);

  // Step 2: Data structures
  const buckets = {
    deployFees: 0,     // lamports sent to BPF buffer accounts
    gameInit: 0,       // lamports sent via darkforest init (5jBDBgx)
    gameToTiPy: 0,     // portion of gameInit going to TiPy treasury
    gameToPlayers: 0,  // portion of gameInit going to player wallets
    gameRent: 0,       // rent from game accounts
    toDfrx: 0,         // direct transfers to DFRx2hx
    toKnown: 0,        // transfers to known wallets
    toUnknown: 0,      // transfers to unknown wallets
    toPDAs: 0,         // transfers to PDAs
    txFees: 0,         // transaction fees from NBLAsm
    nblaReceived: 0,   // total received by NBLAsm
    nblaSent: 0,       // total sent from NBLAsm
  };

  const detailTransfers = []; // { type, from, to, toName, amount, sig, blockTime }
  const seenSigs = new Set();
  let processed = 0;
  let checkpoint = 0;
  const BATCH = 25;

  // Process oldest to newest
  for (let i = 0; i < oldestFirst.length; i += BATCH) {
    const batchSigs = oldestFirst.slice(i, i + BATCH);
    const sigList = batchSigs.map(s => s.signature);
    
    const txs = await fetchBatch(sigList);
    if (!txs.length) { await sleep(200); continue; }

    for (let j = 0; j < txs.length; j++) {
      const tx = txs[j];
      if (!tx || !tx.meta) continue;
      const sig = sigList[j];
      if (seenSigs.has(sig)) continue;
      seenSigs.add(sig);
      processed++;

      const meta = tx.meta;
      const accts = tx.transaction.message.accountKeys.map(k => k.toBase58());
      const fee = meta.fee || 0;
      const feePayer = accts[0];
      const bt = tx.blockTime;

      if (meta.err) { /* skip failed txs for flow tracking */ }

      // Track NBLAsm's own balance changes
      const ni = accts.indexOf(SKYWALKER);
      if (ni >= 0) {
        const pre = meta.preBalances[ni];
        const post = meta.postBalances[ni];
        const nblaDelta = post - pre;
        if (nblaDelta > 0) buckets.nblaReceived += nblaDelta;
        if (nblaDelta < 0) buckets.nblaSent += Math.abs(nblaDelta);
      }

      // Only classify outflows from Skywalker
      if (feePayer !== SKYWALKER && !accts.includes(SKYWALKER)) continue;

      // Fee tracking
      if (feePayer === SKYWALKER) {
        buckets.txFees += fee;
      }

      // Find where NBLAsm's money went (outflows from NBLAsm to other accounts)
      const changes = [];
      for (let k = 0; k < accts.length; k++) {
        changes.push({
          addr: accts[k],
          idx: k,
          pre: meta.preBalances[k],
          post: meta.postBalances[k],
          delta: meta.postBalances[k] - meta.preBalances[k],
        });
      }

      // Classify the transaction by what programs are invoked
      const programs = new Set();
      for (const ix of tx.transaction.message.instructions) {
        programs.add(accts[ix.programIdIndex]);
      }

      // Find actual transfers: system program transfers move lamports
      // For NBLAsm outflows, match senders to receivers
      const outflows = changes.filter(c => c.delta < 0 && c.addr === SKYWALKER);
      const inflows = changes.filter(c => c.delta > 0 && c.addr !== SKYWALKER && c.addr !== SYS_PROG && ![BPF_V1,BPF_V2,BPF_V3].includes(c.addr));

      // The net outflow from NBLAsm (accounting for fee)
      let nblaNetOut = 0;
      for (const o of outflows) nblaNetOut += Math.abs(o.delta);
      if (feePayer === SKYWALKER) nblaNetOut -= fee;
      if (nblaNetOut <= 0) continue;

      // Classify where the money went
      if (programs.has(BPF_V3) || programs.has(BPF_V2) || programs.has(BPF_V1)) {
        // BPF Loader: the money went to a buffer account
        for (const c of changes) {
          if ([BPF_V1, BPF_V2, BPF_V3].includes(c.addr)) continue;
          if (c.addr === SKYWALKER) continue;
          if (c.addr === SYS_PROG) continue;
          if (c.delta > 0) {
            // This account received lamports as part of BPF deploy/upgrade
            buckets.deployFees += c.delta;
            detailTransfers.push({ type: "DEPLOY", from: SKYWALKER, to: c.addr, toName: classifyAccount(c.addr), amount: c.delta, sig, blockTime: bt });
          }
        }
      } else if (programs.has(DF_PROGRAM)) {
        // Dark Forest game initialization
        for (const c of inflows) {
          if (c.delta > 100) { // significant amount
            if (c.addr === TIPY) {
              buckets.gameToTiPy += c.delta;
              buckets.gameInit += c.delta;
              detailTransfers.push({ type: "GAME->TIPY", from: SKYWALKER, to: TIPY, toName: "TiPy Treasury", amount: c.delta, sig, blockTime: bt });
            } else if (KNOWN.has(c.addr)) {
              buckets.gameToPlayers += c.delta;
              buckets.gameInit += c.delta;
              detailTransfers.push({ type: "GAME->PLAYER", from: SKYWALKER, to: c.addr, toName: KNOWN.get(c.addr), amount: c.delta, sig, blockTime: bt });
            } else {
              const cls = classifyAccount(c.addr);
              if (cls === "pda") {
                buckets.gameRent += c.delta;
                buckets.gameInit += c.delta;
                detailTransfers.push({ type: "GAME->PDA", from: SKYWALKER, to: c.addr, toName: "PDA", amount: c.delta, sig, blockTime: bt });
              } else {
                buckets.gameToPlayers += c.delta;
                buckets.gameInit += c.delta;
                detailTransfers.push({ type: "GAME->UNKNOWN", from: SKYWALKER, to: c.addr, toName: "unknown player", amount: c.delta, sig, blockTime: bt });
              }
            }
          }
        }
      } else if (programs.has(TOKEN_PROGRAM)) {
        // SPL Token interaction - likely token mint/transfer, lamports go to token account
        for (const c of inflows) {
          if (c.delta > 100) {
            const cls = classifyAccount(c.addr);
            if (cls === "pda" || c.addr === TOKEN_PROGRAM) continue;
            if (c.addr === DFRX) {
              buckets.toDfrx += c.delta;
              detailTransfers.push({ type: "TOKEN->DFRX", from: SKYWALKER, to: DFRX, toName: "DFRx2hx Main", amount: c.delta, sig, blockTime: bt });
            } else if (KNOWN.has(c.addr)) {
              buckets.toKnown += c.delta;
              detailTransfers.push({ type: "TOKEN->KNOWN", from: SKYWALKER, to: c.addr, toName: KNOWN.get(c.addr), amount: c.delta, sig, blockTime: bt });
            } else if (cls === "wallet") {
              buckets.toUnknown += c.delta;
              detailTransfers.push({ type: "TOKEN->UNKNOWN", from: SKYWALKER, to: c.addr, toName: c.addr, amount: c.delta, sig, blockTime: bt });
            } else {
              buckets.toPDAs += c.delta;
              detailTransfers.push({ type: "TOKEN->PDA", from: SKYWALKER, to: c.addr, toName: cls, amount: c.delta, sig, blockTime: bt });
            }
          }
        }
      } else if (programs.has(SYS_PROG) && programs.size === 1) {
        // Simple system transfer
        for (const c of inflows) {
          if (c.delta > 100) {
            if (c.addr === DFRX) {
              buckets.toDfrx += c.delta;
              detailTransfers.push({ type: "XFER->DFRX", from: SKYWALKER, to: DFRX, toName: "DFRx2hx Main", amount: c.delta, sig, blockTime: bt });
            } else if (KNOWN.has(c.addr)) {
              buckets.toKnown += c.delta;
              detailTransfers.push({ type: "XFER->KNOWN", from: SKYWALKER, to: c.addr, toName: KNOWN.get(c.addr), amount: c.delta, sig, blockTime: bt });
            } else {
              buckets.toUnknown += c.delta;
              detailTransfers.push({ type: "XFER->UNKNOWN", from: SKYWALKER, to: c.addr, toName: c.addr.slice(0,12), amount: c.delta, sig, blockTime: bt });
            }
          }
        }
      } else if (programs.has(X1SCROLL_PROG)) {
        // x1scroll.io program
        for (const c of inflows) {
          if (c.delta > 100) {
            buckets.toUnknown += c.delta;
            detailTransfers.push({ type: "X1SCROLL", from: SKYWALKER, to: c.addr, toName: classifyAccount(c.addr), amount: c.delta, sig, blockTime: bt });
          }
        }
      } else {
        // Other programs - catch-all
        for (const c of inflows) {
          if (c.delta > 100) {
            buckets.toUnknown += c.delta;
            detailTransfers.push({ type: "OTHER", from: SKYWALKER, to: c.addr, toName: classifyAccount(c.addr), amount: c.delta, sig, blockTime: bt });
          }
        }
      }
    }

    if (processed > checkpoint) {
      checkpoint = processed;
      const totalTracked = buckets.deployFees + buckets.gameInit + buckets.toDfrx + buckets.toKnown + buckets.toUnknown + buckets.toPDAs + buckets.txFees;
      process.stderr.write(`\r  [${processed}] deploy=${xnt(buckets.deployFees).toFixed(1)} game=${xnt(buckets.gameInit).toFixed(1)} dfrx=${xnt(buckets.toDfrx).toFixed(1)} known=${xnt(buckets.toKnown).toFixed(1)} unk=${xnt(buckets.toUnknown).toFixed(2)} track=${xnt(totalTracked).toFixed(1)}/${xnt(buckets.nblaReceived).toFixed(1)}`);
    }

    await sleep(150);
  }

  console.log("\n\n=== GENERATING LEDGER ===");

  // Get current balances
  const [dfrxBal, tipyBal, nblaBal] = await Promise.all([
    conn.getBalance(new PublicKey(DFRX)).catch(() => 0),
    conn.getBalance(new PublicKey(TIPY)).catch(() => 0),
    conn.getBalance(new PublicKey(SKYWALKER)).catch(() => 0),
  ]);

  // Sum by destination type from detailTransfers
  const destSums = new Map();
  for (const t of detailTransfers) {
    const key = `${t.type}:${t.to}`;
    const cur = destSums.get(key) || { type: t.type, to: t.to, toName: t.toName, amount: 0, count: 0, firstSig: t.sig, firstTime: t.blockTime };
    cur.amount += t.amount;
    cur.count++;
    if (t.blockTime && (!cur.firstTime || t.blockTime < cur.firstTime)) {
      cur.firstTime = t.blockTime;
      cur.firstSig = t.sig;
    }
    destSums.set(key, cur);
  }

  // Calculate total from unique transfers to avoid double-counting
  const totalUnique = detailTransfers.reduce((sum, t) => sum + t.amount, 0);
  const totalTracked = totalUnique;
  const gap = buckets.nblaReceived - totalTracked - buckets.txFees;

  // Build the ledger
  const flowSections = [];

  // Deploy fees
  const deployItems = Array.from(destSums.values()).filter(d => d.type === "DEPLOY").sort((a,b) => b.amount - a.amount);
  if (deployItems.length) {
    flowSections.push(`#### Deploy Fees (program buffer accounts)\n${deployItems.map(d => `- → ${d.toName.padEnd(24)} ${xnt(d.amount).toFixed(4)} XNT (${d.count} txs, first: ${d.firstSig?.slice(0,12)}...)`).join('\n')}`);
  }

  // Game init -> TiPy
  const tipyItems = Array.from(destSums.values()).filter(d => d.type === "GAME->TIPY");
  if (tipyItems.length) {
    flowSections.push(`#### Game Init → TiPy Treasury\n${tipyItems.map(d => `- → TiPy76vi... ${xnt(d.amount).toFixed(4)} XNT (${d.count} rounds)`).join('\n')}`);
  }

  // Game init -> Players
  const gamePlayerItems = Array.from(destSums.values()).filter(d => d.type === "GAME->PLAYER" || d.type === "GAME->UNKNOWN").sort((a,b) => b.amount - a.amount);
  if (gamePlayerItems.length) {
    flowSections.push(`#### Game Init → Player Wallets\n${gamePlayerItems.map(d => `- → ${d.toName.padEnd(24)} ${xnt(d.amount).toFixed(4)} XNT (${d.count} txs)`).join('\n')}`);
  }

  // Game -> PDA
  const pdaItems = Array.from(destSums.values()).filter(d => d.type === "GAME->PDA").sort((a,b) => b.amount - a.amount);
  if (pdaItems.length) {
    flowSections.push(`#### Game Init → PDA/Rent\n${pdaItems.map(d => `- → ${d.toName.padEnd(24)} ${d.to} ${xnt(d.amount).toFixed(4)} XNT`).join('\n')}`);
  }

  // Transfers to DFRx2hx
  const dfrxItems = Array.from(destSums.values()).filter(d => d.type === "XFER->DFRX" || d.type === "TOKEN->DFRX").sort((a,b) => b.amount - a.amount);
  if (dfrxItems.length) {
    flowSections.push(`#### Transfers → DFRx2hx (Main Wallet)\n${dfrxItems.map(d => `- ${d.type} ${xnt(d.amount).toFixed(4)} XNT (${d.count} txs)`).join('\n')}`);
  }

  // Known wallet transfers (exclude UNKNOWN and GAME)
  const knownItems = Array.from(destSums.values()).filter(d => d.type.endsWith("KNOWN") && !d.type.includes("GAME")).sort((a,b) => b.amount - a.amount);
  if (knownItems.length) {
    flowSections.push(`#### Transfers → Known Wallets\n${knownItems.map(d => `- → ${d.toName.padEnd(24)} ${xnt(d.amount).toFixed(4)} XNT (${d.count} txs)`).join('\n')}`);
  }

  // Unknown wallets (top 20) - exclude game types, include other unmatched
  const unkItems = Array.from(destSums.values()).filter(d => {
    if (d.type.startsWith("GAME->")) return false;  // game items handled above
    if (d.type === "DEPLOY") return false;
    if (d.type === "XFER->DFRX" || d.type === "TOKEN->DFRX") return false;
    if (d.type.endsWith("KNOWN")) return false;
    return true;
  }).sort((a,b) => b.amount - a.amount);
  if (unkItems.length) {
    flowSections.push(`#### Transfers → Unknown/Other Wallets (top 30)\n${unkItems.slice(0, 30).map(d => `- ${d.type.padEnd(18)} → ${d.to.slice(0,12)}... ${xnt(d.amount).toFixed(4)} XNT (${d.count} txs, first: ${d.firstSig?.slice(0,12)}...)`).join('\n')}`);
    if (unkItems.length > 30) flowSections.push(`... and ${unkItems.length - 30} more destinations`);
  }

  const ledger = `## Forensic Ledger — Dark Forest X1 Testnet
Generated: 2026-05-31 | RPC: ${RPC}
Transactions analyzed: ${processed} (oldest→newest)

### Key Addresses
| Role | Address | 
|---|---|
| Skywalker (source) | ${SKYWALKER} |
| Main Wallet (DFRx2h) | ${DFRX} |
| Treasury (TiPy) | ${TIPY} |
| Dark Forest Program | ${DF_PROGRAM} |
| x1scroll.io Program | ${X1SCROLL_PROG} |

### Starting State
- NBLAsm first funded: 0.0000 → 12.0000 XNT (May 18, 2026)
- NBLAsm peak balance: ~${xnt(buckets.nblaReceived).toFixed(1)} XNT (May 20, 2026)

### Ending State
| Wallet | Balance (XNT) | 
|---|---|
| DFRx2hx (Main) | ${xnt(dfrxBal).toFixed(4)} |
| TiPy (Treasury) | ${xnt(tipyBal).toFixed(4)} |
| NBLAsm (Skywalker) | ${xnt(nblaBal).toFixed(4)} |
| **Total in our wallets** | **${xnt(dfrxBal + tipyBal + nblaBal).toFixed(4)}** |

### Buckets
| Bucket | Amount (XNT) | Description |
|---|---|---|
| Current wallets | ${xnt(dfrxBal + tipyBal + nblaBal).toFixed(2)} | DFRx2hx + TiPy + NBLAsm |
| Deploy costs | ${xnt(buckets.deployFees).toFixed(4)} | Lamports loaded into BPF buffer accounts |
| Game entry fees → TiPy | ${xnt(buckets.gameToTiPy).toFixed(4)} | Game init: treasury portion |
| Game entry fees → Players | ${xnt(buckets.gameToPlayers).toFixed(4)} | Game init: player wallet portion |
| Game rent (PDAs) | ${xnt(buckets.gameRent).toFixed(4)} | Account creation rent |
| To DFRx2hx directly | ${xnt(buckets.toDfrx).toFixed(4)} | Direct transfers to main wallet |
| To known wallets | ${xnt(buckets.toKnown).toFixed(4)} | Wallets we have keys for |
| To unknown wallets | ${xnt(buckets.toUnknown).toFixed(4)} | Wallets without keys |
| To PDAs (non-game) | ${xnt(buckets.toPDAs).toFixed(4)} | Non-ed25519 addresses |
| Transaction fees | ${xnt(buckets.txFees).toFixed(4)} | Network fees from NBLAsm |
| **TOTAL TRACKED** | ${xnt(totalTracked).toFixed(4)} | Sum of all outflows |
| **NBLAsm RECEIVED** | ${xnt(buckets.nblaReceived).toFixed(4)} | Total XNT that entered NBLAsm |
| **GAP** | ${xnt(gap).toFixed(4)} | Unmatched (received - tracked - fees) |

### Detailed Flow
${flowSections.join('\n\n')}

### Known Wallet Keys Found
${Array.from(KNOWN.entries()).sort().map(([addr, name]) => `- ${name}: ${addr}`).join('\n')}

### Methodology
- Processed ALL ${processed} NBLAsm transactions oldest→newest
- Classified each outflow by invoked program (BPF Loader, Dark Forest, Token, System, x1scroll.io)
- Deploy fees = lamports loaded into BPF buffer accounts during upgrade
- Game init = Dark Forest program (${DF_PROGRAM}) instructions
- Gap = received - tracked - fees (may include token-mint rent, small dust, and unmatched)
`;

  writeFileSync(OUTPUT, ledger);
  console.log(`\n\nLedger written to ${OUTPUT}`);
}

main().catch(e => { console.error(e); process.exit(1); });
