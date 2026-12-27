import { Connection, PublicKey } from "@solana/web3.js";

const conn = new Connection("https://rpc.testnet.x1.xyz", "confirmed");
const NBLA = new PublicKey("NBLAsmKbxKW9cwJy7cfAhWMY9HJSwMj87qRWy6E3YGY");

// Get ALL transaction history - go back as far as possible
let allSigs = [];
let before = undefined;
while (true) {
  const batch = await conn.getSignaturesForAddress(NBLA, {limit: 100, before});
  if (batch.length === 0) break;
  allSigs.push(...batch);
  before = batch[batch.length-1].signature;
  if (batch.length < 100) break;
}

console.log(`Total NBLA transactions found: ${allSigs.length}`);
console.log(`Oldest tx: ${new Date(allSigs[allSigs.length-1].blockTime*1000).toLocaleString("en-US", {timeZone:"America/Detroit"})}`);
console.log(`\nLooking for large inbound transfers (>50 XNT)...`);

// Check oldest transactions for the 500 XNT deposit
for (const s of allSigs.slice(-20)) {
  const dt = new Date(s.blockTime*1000).toLocaleString("en-US", {timeZone:"America/Detroit"});
  try {
    const tx = await conn.getTransaction(s.signature, {maxSupportedTransactionVersion:1});
    if (!tx) continue;
    const accts = tx.transaction.message.staticAccountKeys || [];
    const pre = tx.meta?.preBalances || [];
    const post = tx.meta?.postBalances || [];
    const nblaIdx = accts.findIndex(a => a.toString() === NBLA.toString());
    if (nblaIdx === -1) continue;
    const diff = (post[nblaIdx] - pre[nblaIdx]) / 1e9;
    if (diff > 10) {
      const sender = accts[0]?.toString();
      console.log(`⬆️  +${diff.toFixed(4)} XNT on ${dt}`);
      console.log(`    From: ${sender}`);
      console.log(`    TX: ${s.signature.slice(0,40)}...`);
    }
  } catch(e) {}
}
