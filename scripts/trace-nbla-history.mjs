import { Connection, PublicKey } from "@solana/web3.js";

const conn = new Connection("https://rpc.testnet.x1.xyz", "confirmed");
const NBLA = new PublicKey("NBLAsmKbxKW9cwJy7cfAhWMY9HJSwMj87qRWy6E3YGY");

// Get full transaction history
const sigs = await conn.getSignaturesForAddress(NBLA, {limit: 50});
console.log(`=== NBLA TRANSACTION HISTORY (last ${sigs.length} txs) ===\n`);

for (const s of sigs) {
  const dt = new Date(s.blockTime*1000).toLocaleString("en-US", {timeZone:"America/Detroit"});
  try {
    const tx = await conn.getTransaction(s.signature, {maxSupportedTransactionVersion:1});
    if (!tx) { console.log(`${dt}: no data`); continue; }
    
    const accts = tx.transaction.message.staticAccountKeys || 
                  tx.transaction.message.accountKeys || [];
    const pre = tx.meta?.preBalances || [];
    const post = tx.meta?.postBalances || [];
    
    // Find NBLA index
    const nblaIdx = accts.findIndex(a => a.toString() === NBLA.toString());
    if (nblaIdx === -1) continue;
    
    const diff = (post[nblaIdx] - pre[nblaIdx]) / 1e9;
    if (Math.abs(diff) < 0.0001) continue;
    
    const sign = diff > 0 ? "⬆️ IN " : "⬇️ OUT";
    console.log(`${sign} ${Math.abs(diff).toFixed(4)} XNT | ${dt} | ${s.signature.slice(0,20)}...`);
  } catch(e) {
    // skip
  }
}

const bal = await conn.getBalance(NBLA);
console.log(`\nCurrent NBLA balance: ${bal/1e9} XNT`);
