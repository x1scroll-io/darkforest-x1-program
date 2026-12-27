const { Connection, PublicKey } = require("@solana/web3.js");
const { readFileSync } = require("fs");

const addr = readFileSync("/root/.openclaw/workspace/memory/keys/NBLAsmKbxKW9cwJy7cfAhWMY9HJSwMj87qRWy6E3YGY.json", "utf8");
const kp = require("@solana/web3.js").Keypair.fromSecretKey(Buffer.from(JSON.parse(addr)));

async function main() {
  const c = new Connection("https://rpc.testnet.x1.xyz", "confirmed");
  const nbla = kp.publicKey;
  console.log("NBLAsm addr:", nbla.toBase58());

  let all = [], before;
  for (let i = 0; i < 10; i++) {
    const sigs = await c.getSignaturesForAddress(nbla, { limit: 100, before });
    all = all.concat(sigs);
    if (sigs.length < 100) break;
    before = sigs[sigs.length - 1].signature;
  }

  let outTotal = 0, inTotal = 0;
  const byRecv = {};

  for (const s of all) {
    try {
      const tx = await c.getTransaction(s.signature, { commitment: "confirmed", maxSupportedTransactionVersion: 1 });
      if (!tx || !tx.meta) continue;
      const pre = tx.meta.preBalances;
      const post = tx.meta.postBalances;
      const accts = tx.transaction.message.staticAccountKeys;
      const idx = accts.findIndex(a => a.equals(nbla));
      if (idx < 0) continue;
      const change = (post[idx] - pre[idx]) / 1e9;
      if (Math.abs(change) < 0.001) continue;
      if (change > 0) inTotal += change;
      else {
        outTotal -= change;
        for (let j = 0; j < accts.length; j++) {
          if (j === idx) continue;
          const diff = (post[j] - pre[j]) / 1e9;
          if (diff > 0.001) byRecv[accts[j].toBase58()] = (byRecv[accts[j].toBase58()] || 0) - change;
        }
      }
    } catch(e) {}
  }

  const bal = await c.getBalance(nbla);
  console.log("\n=== NBLAsm FULL ACCOUNTING ===");
  console.log("Txns:", all.length);
  console.log("Inflows:  " + inTotal.toFixed(2) + " XNT");
  console.log("Outflows: " + outTotal.toFixed(2) + " XNT");
  console.log("Balance:  " + (bal/1e9).toFixed(2) + " XNT");
  console.log("Unaccounted: " + (500 - bal/1e9 - outTotal + inTotal).toFixed(2) + " XNT");

  console.log("\n--- Where the 500 XNT went ---");
  let acctOut = 0;
  for (const [recv, amt] of Object.entries(byRecv).sort((a,b) => b[1] - a[1])) {
    const b2 = await c.getBalance(new PublicKey(recv));
    const label = {
      "FSD3mywrvcFKE8AB4mwwQJkeHaftYsmtGw8cux6EhiR6": "FSD3",
      "TiPy76viRMRTcKsZMfNp9enh2cCfaUXg3LPdjtpmBDu": "TiPy",
      "DFRx2hxTXmJDaUb8vQbdBLX5sBimvQ4HZvb33Kx9xsWi": "DFRx2hx",
    }[recv] || recv.slice(0,15);
    console.log("  " + label.padEnd(20) + " " + amt.toFixed(2).padStart(8) + " XNT  (now: " + (b2/1e9).toFixed(2) + ")");
    acctOut += amt;
  }

  console.log("\n--- Summary ---");
  console.log("NBLAsm received:         " + inTotal.toFixed(2) + " XNT");
  console.log("NBLAsm sent out:        " + outTotal.toFixed(2) + " XNT (to wallets above)");
  console.log("NBLAsm current bal:      " + (bal/1e9).toFixed(2) + " XNT");
  console.log("");
  console.log("Accounted for:          " + (outTotal + bal/1e9).toFixed(2) + " XNT");
  console.log("Gap (fees + old agents): " + (500 - outTotal - bal/1e9).toFixed(2) + " XNT");
}

main().catch(e => console.log("ERROR:", e.message));
