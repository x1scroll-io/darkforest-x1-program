import { Connection, PublicKey } from "@solana/web3.js";

const c = new Connection("https://rpc.testnet.x1.xyz", "confirmed");
const nbla = new PublicKey("NBLAsmKbxKW9cwJy7cfAhWMY9HJSw87qRWy6E3YGY");

let all = [];
let before;
for (let i = 0; i < 20; i++) {
  const sigs = await c.getSignaturesForAddress(nbla, { limit: 100, before });
  all = all.concat(sigs);
  if (sigs.length < 100) break;
  before = sigs[sigs.length - 1].signature;
  await new Promise(r => setTimeout(r, 500));
}

const outflows = [];
const inflows = [];

for (const s of all) {
  try {
    const tx = await c.getTransaction(s.signature, { commitment: "confirmed", maxSupportedTransactionVersion: 1 });
    if (!tx || !tx.meta) continue;
    const pre = tx.meta.preBalances;
    const post = tx.meta.postBalances;
    const accounts = tx.transaction.message.staticAccountKeys;
    const idx = accounts.findIndex(a => a.toBase58() === "NBLAsmKbxKW9cwJy7cfAhWMY9HJSw87qRWy6E3YGY");
    if (idx < 0) continue;
    const change = (post[idx] - pre[idx]) / 1e9;
    const dt = new Date(s.blockTime * 1000).toISOString().slice(0, 19);
    if (Math.abs(change) < 0.0001) continue;
    
    const entry = { dt, amount: Math.abs(change), sig: s.signature.slice(0,15) };
    if (change > 0) {
      inflows.push(entry);
    } else {
      // Find recipient
      entry.fee = (tx.meta.fee || 0) / 1e9;
      for (let j = 0; j < accounts.length; j++) {
        if (j !== idx) {
          const diff = (post[j] - pre[j]) / 1e9;
          if (diff > 0.0001) {
            entry.to = accounts[j].toBase58();
            entry.toAmt = diff;
          }
        }
      }
      outflows.push(entry);
    }
  } catch(e) {}
}

// Summarize
let totalIn = inflows.reduce((s,i) => s + i.amount, 0);
let totalOut = outflows.reduce((s,o) => s + o.amount, 0);
let bal = await c.getBalance(nbla);

console.log("NBLAsm — FULL ACCOUNTING");
console.log("Total transactions: " + all.length);
console.log("\nINFLOWS: " + totalIn.toFixed(4) + " XNT");
for (const i of inflows) console.log("  +" + i.amount.toFixed(4) + " on " + i.dt + " " + i.sig);
console.log("\nOUTFLOWS: " + totalOut.toFixed(4) + " XNT");
for (const o of outflows) {
  const toName = o.to ? o.to.slice(0,25) + (o.toAmt ? " (+" + o.toAmt.toFixed(4) + ")" : "") : "fees";
  console.log("  -" + o.amount.toFixed(4) + " on " + o.dt + " → " + toName + " " + o.sig);
}

console.log("\n--- BY RECIPIENT ---");
const byTo = {};
for (const o of outflows) {
  if (o.to) byTo[o.to] = (byTo[o.to] || 0) + o.amount;
}
for (const [addr, amt] of Object.entries(byTo).sort((a,b) => b[1] - a[1])) {
  console.log("  " + addr.slice(0,25).padEnd(28) + " " + amt.toFixed(4) + " XNT");
}

console.log("\nBALANCE: " + (bal/1e9).toFixed(4) + " XNT");
console.log("NET: " + (totalIn - totalOut).toFixed(4) + " XNT");
console.log("EXPECTED BAL: " + (totalIn - totalOut + bal/1e9).toFixed(4) + " XNT");
