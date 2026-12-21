//! Kani harnesses. `kani::any()` stands for every possible value, so each
//! harness covers all balances, accounts and amounts for a 3-account ledger.

use crate::Ledger;

const ACCOUNTS: usize = 3;

fn any_ledger() -> Ledger<ACCOUNTS> {
    Ledger::new(kani::any())
}

/// Expected to FAIL. This is the bug.
#[kani::proof]
#[kani::unwind(5)]
fn naive_keeps_supply() {
    let mut ledger = any_ledger();
    let before = ledger.total_supply();
    let _ = ledger.transfer_naive(kani::any(), kani::any(), kani::any());
    assert!(ledger.total_supply() == before, "total supply changed");
}

/// Passes, which shows that sending to yourself is the only way to hit the bug.
#[kani::proof]
#[kani::unwind(5)]
fn naive_keeps_supply_between_different_accounts() {
    let mut ledger = any_ledger();
    let before = ledger.total_supply();
    let from: usize = kani::any();
    let to: usize = kani::any();
    kani::assume(from != to);
    let _ = ledger.transfer_naive(from, to, kani::any());
    assert!(ledger.total_supply() == before, "total supply changed");
}

#[kani::proof]
#[kani::unwind(5)]
fn fixed_keeps_supply() {
    let mut ledger = any_ledger();
    let before = ledger.total_supply();
    let _ = ledger.transfer_fixed(kani::any(), kani::any(), kani::any());
    assert!(ledger.total_supply() == before, "total supply changed");
}

/// Keeping the supply fixed is not enough: a transfer that does nothing would
/// pass that check too. This one says that the money really moves.
#[kani::proof]
#[kani::unwind(5)]
fn fixed_moves_the_right_amount() {
    let mut ledger = any_ledger();
    let before = *ledger.balances();
    let from: usize = kani::any();
    let to: usize = kani::any();
    let amount: u64 = kani::any();
    let result = ledger.transfer_fixed(from, to, amount);
    kani::cover!(
        result.is_ok() && from != to && amount > 0,
        "a real transfer"
    );

    for i in 0..ACCOUNTS {
        let after = ledger.balances()[i];
        if result.is_err() || from == to || (i != from && i != to) {
            assert!(after == before[i], "an unrelated balance changed");
        } else if i == from {
            assert!(after == before[i] - amount, "sender balance is wrong");
        } else {
            assert!(after == before[i] + amount, "receiver balance is wrong");
        }
    }
}
