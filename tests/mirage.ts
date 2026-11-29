import * as anchor from "@coral-xyz/anchor";
import { Program } from "@coral-xyz/anchor";
import { Mirage } from "../target/types/mirage";
import { assert } from "chai";

describe("mirage", () => {
  const provider = anchor.AnchorProvider.env();
  anchor.setProvider(provider);
  const program = anchor.workspace.Mirage as Program<Mirage>;

  it("initializes the pool", async () => {
    await program.methods.initialize(50).accounts({}).rpc();
    const pool = await program.account.pool.fetch(
      anchor.web3.PublicKey.findProgramAddressSync(
        [Buffer.from("pool")],
        program.programId
      )[0]
    );
    assert.equal(pool.feeBps, 50);
    assert.equal(pool.paused, false);
  });

  it("rejects a zero commitment", async () => {
    try {
      await program.methods
        .deposit(Array(32).fill(0))
        .accounts({})
        .rpc();
      assert.fail("expected revert");
    } catch (e) {
      assert.include(e.toString(), "InvalidCommitment");
    }
  });
});
