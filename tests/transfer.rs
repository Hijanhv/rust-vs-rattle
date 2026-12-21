use rust_vs_rattle::{Ledger, TransferError};

type Transfer = fn(&mut Ledger<3>, usize, usize, u64) -> Result<(), TransferError>;

const BOTH: [Transfer; 2] = [Ledger::transfer_naive, Ledger::transfer_fixed];

// The tests most people would write. The buggy version passes all of them.

#[test]
fn moves_tokens_between_two_accounts() {
    for transfer in BOTH {
        let mut ledger = Ledger::new([100, 50, 0]);
        assert_eq!(transfer(&mut ledger, 0, 1, 30), Ok(()));
        assert_eq!(ledger.balances(), &[70, 80, 0]);
        assert_eq!(ledger.total_supply(), 150);
    }
}

#[test]
fn rejected_transfers_change_nothing() {
    let cases = [
        (0, 1, 101, TransferError::InsufficientFunds),
        (0, 9, 1, TransferError::NoSuchAccount),
        (9, 0, 1, TransferError::NoSuchAccount),
        (0, 2, 1, TransferError::Overflow),
    ];
    for transfer in BOTH {
        for (from, to, amount, error) in cases {
            let start = Ledger::new([100, 50, u64::MAX]);
            let mut ledger = start.clone();
            assert_eq!(transfer(&mut ledger, from, to, amount), Err(error));
            assert_eq!(ledger, start);
        }
    }
}

// The test that is easy to forget.

#[test]
fn naive_self_transfer_creates_tokens() {
    let mut ledger = Ledger::new([100, 50, 0]);
    assert_eq!(ledger.transfer_naive(0, 0, 30), Ok(()));
    assert_eq!(ledger.balances(), &[130, 50, 0]);
    assert_eq!(ledger.total_supply(), 180);
}

#[test]
fn fixed_self_transfer_changes_nothing() {
    let start = Ledger::new([100, u64::MAX, 0]);
    let mut ledger = start.clone();
    assert_eq!(ledger.transfer_fixed(0, 0, 30), Ok(()));
    assert_eq!(ledger.transfer_fixed(1, 1, 1), Ok(()));
    assert_eq!(
        ledger.transfer_fixed(0, 0, 101),
        Err(TransferError::InsufficientFunds)
    );
    assert_eq!(ledger, start);
}
