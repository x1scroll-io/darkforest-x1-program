import { Connection, Keypair, PublicKey } from "@solana/web3.js";
import { readFileSync } from "fs";

const conn = new Connection("https://rpc.testnet.x1.xyz", "confirmed");
const adminKp = Keypair.fromSecretKey(Uint8Array.from(JSON.parse(readFileSync("/root/.openclaw/workspace/memory/keys/DFRx2hxTXmJDaUb8vQbdBLX5sBimvQ4HZvb33Kx9xsWi.json"))));

let allSigs = [];
let before = undefined;
while (true) {
  const batch = await conn.getSignaturesForAddress(adminKp.publicKey, {limit:100, before});
  if (batch.length === 0) break;
  allSigs.push(...batch);
  before = batch[batch.length-1].signature;
  if (batch.length < 100) break;
}

console.log(`Admin wallet: ${adminKp.publicKey.toBase58()}`);
console.log(`Total txs: ${allSigs.length}`);
if (allSigs.length > 0) {
  console.log(`Oldest: ${new Date(allSigs[allSigs.length-1].blockTime*1000).toLocaleString("en-US",{timeZone:"America/Detroit"})}`);
}

console.log("\nLarge inbound transfers (>50 XNT):");
for (const s of allSigs.slice(-30)) {
  try {
    const tx = await conn.getTransaction(s.signature, {maxSupportedTransactionVersion:1});
    if (!tx) continue;
    const accts = tx.transaction.message.staticAccountKeys || [];
    const pre = tx.meta?.preBalances || [];
    const post = tx.meta?.postBalances || [];
    const idx = accts.findIndex(a => a.toString() === adminKp.publicKey.toString());
    if (idx === -1) continue;
    const diff = (post[idx] - pre[idx]) / 1e9;
    if (diff > 50) {
      const dt = new Date(s.blockTime*1000).toLocaleString("en-US",{timeZone:"America/Detroit"});
      console.log(`  +${diff.toFixed(4)} XNT | ${dt} | from: ${accts[0]?.toString().slice(0,20)}...`);
    }
  } catch(e) {}
}

// Check FSD3 wallet too - that's Mr Esters' wallet
const fsd3 = new PublicKey("FSD3mywrvcFKE8AB4mwwQJkeHaftYsmtGw8cux6EhiR6");
const fsd3bal = await conn.getBalance(fsd3);
console.log(`\nFSD3 wallet balance: ${fsd3bal/1e9} XNT`);
