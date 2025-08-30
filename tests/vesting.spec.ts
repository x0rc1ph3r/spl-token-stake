import * as anchor from '@coral-xyz/anchor'
import { Program } from '@coral-xyz/anchor'
import { Keypair, LAMPORTS_PER_SOL, PublicKey } from '@solana/web3.js'
import { Vesting } from '../target/types/vesting'
import { createMint, getOrCreateAssociatedTokenAccount, mintTo } from '@solana/spl-token'

describe('vesting', () => {
  // Configure the client to use the local cluster.
  const provider = anchor.AnchorProvider.env()
  anchor.setProvider(provider)

  const connection = provider.connection;
  const payer = provider.wallet as anchor.Wallet;

  const program = anchor.workspace.Vesting as Program<Vesting>;

  let mint: PublicKey;

  const receiver = new anchor.Wallet(payer.payer)

  const DECIMALS = 6;

  it('Lock tokens', async () => {

    mint = await createMint(
      connection,                 // Solana connection
      payer.payer,                // Fee payer
      payer.publicKey,    // Mint authority
      null,                       // Freeze authority (optional)
      DECIMALS                           // Decimals
    );

    const signerAta = (await getOrCreateAssociatedTokenAccount(
      connection,
      payer.payer,                // Fee payer
      mint,                       // Mint address
      payer.publicKey          // Owner of the token account
    )).address;

    const mintAmount = 1000 * 10 ** DECIMALS;
    await mintTo(
      connection,
      payer.payer,                // Fee payer
      mint,                       // Mint address
      signerAta,       // Destination token account
      payer.publicKey,              // Authority to mint tokens
      mintAmount                  // Amount to mint
    );

    await program.methods
      .lock(
        new anchor.BN(100),
      )
      .accounts({
        signerAta,
        mint
      })
      .rpc()

    const [userInfo] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_info"), payer.publicKey.toBuffer(), mint.toBuffer()],
      program.programId
    )

    const userInfoData = await program.account.userInfo.fetch(userInfo);

    console.log("Locking:");
    console.table({
      "Mint address": userInfoData.mint.toBase58(),
      "Amount Locked": userInfoData.amountLocked.toNumber(),
    });

    expect(userInfoData.mint).toEqual(mint);
  })

  it('Unlock tokens', async () => {
    await program.methods
      .unlock(new anchor.BN(100))
      .accounts({
        signer: receiver.publicKey,
        mint
      })
      .signers([receiver.payer])
      .rpc()

    const [userInfo] = PublicKey.findProgramAddressSync(
      [Buffer.from("user_info"), payer.publicKey.toBuffer(), mint.toBuffer()],
      program.programId
    )

    const userInfoData = await program.account.userInfo.fetch(userInfo);

    console.log("Unlocking:");
    console.table({
      "Mint address": userInfoData.mint.toBase58(),
      "Amount Locked": userInfoData.amountLocked.toNumber(),
    });

  })

 // This should fail bcoz user has not locked enough tokens
  it('Unlock more tokens than locked', async () => {
    await expect(
      program.methods
        .unlock(new anchor.BN(100))
        .accounts({
          signer: receiver.publicKey,
          mint,
        })
        .signers([receiver.payer])
        .rpc()
    ).rejects.toThrow();
  });


})
