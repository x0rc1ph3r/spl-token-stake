# Vesting Program (Anchor + Jest Tests)

This project demonstrates a **Solana vesting program** written using [Anchor](https://www.anchor-lang.com/) with unit tests written in **Jest**.  
It covers basic functionality for locking tokens, unlocking tokens, and ensuring users cannot unlock more than what is locked.

---

## 📦 Dependencies

This project uses:

- [@coral-xyz/anchor](https://www.npmjs.com/package/@coral-xyz/anchor) — Solana smart contract framework  
- [@solana/web3.js](https://www.npmjs.com/package/@solana/web3.js) — Solana JavaScript SDK  
- [@solana/spl-token](https://www.npmjs.com/package/@solana/spl-token) — SPL Token utilities  
- [jest](https://jestjs.io/) — JavaScript testing framework  

---

## ⚙️ Setup

1. **Install dependencies**
   ```bash
   npm install
   ```

2. **Start a local Solana test validator**
   ```bash
   solana-test-validator
   ```

3. **Build and deploy the Anchor program**
   ```bash
   anchor build
   anchor deploy
   ```

4. **Run the tests**
   ```bash
   anchor test
   ```
---

## 🧪 Tests Explained

The test file is located at:

```
tests/vesting.test.ts
```

It contains the following test cases:

### 1. **Lock tokens**
- Creates a new SPL token mint.
- Mints tokens to the signer’s associated token account (ATA).
- Calls the `lock` instruction of the vesting program.
- Verifies that the locked amount is recorded in the program’s `userInfo` account.

### 2. **Unlock tokens**
- Calls the `unlock` instruction to release tokens.
- Fetches the `userInfo` account to verify state changes.

### 3. **Unlock more tokens than locked (expected failure)**
- Attempts to unlock more tokens than currently locked.
- Uses Jest’s `.rejects.toThrow()` to assert that the transaction **fails**.

---

## 📂 Example Output

During test runs, you’ll see console tables like:

```
Locking:
┌───────────────┬──────────────────────────────────────────────┐
│   (index)     │                   Values                     │
├───────────────┼──────────────────────────────────────────────┤
│ Mint address  │ Hc...3P                                       │
│ Amount Locked │ 100                                           │
└───────────────┴──────────────────────────────────────────────┘

Unlocking:
┌───────────────┬──────────────────────────────────────────────┐
│   (index)     │                   Values                     │
├───────────────┼──────────────────────────────────────────────┤
│ Mint address  │ Hc...3P                                       │
│ Amount Locked │ 0                                             │
└───────────────┴──────────────────────────────────────────────┘
```

---

## 🛠️ Notes

- The **receiver** wallet is derived from the payer’s keypair for testing unlocks.  
- The `Unlock more tokens than locked` test ensures program safety by rejecting invalid unlock attempts.  
- Adjust the `DECIMALS` constant and `mintAmount` as needed for your use case.

---

## 📜 License

MIT
