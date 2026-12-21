//! A tiny token ledger with two versions of `transfer`.
//!
//! The naive version creates tokens when an account sends to itself.
//! It is safe Rust and it compiles without a warning.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TransferError {
    NoSuchAccount,
    InsufficientFunds,
    Overflow,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Ledger<const N: usize> {
    balances: [u64; N],
}

impl<const N: usize> Ledger<N> {
    pub fn new(balances: [u64; N]) -> Self {
        Self { balances }
    }

    pub fn balances(&self) -> &[u64; N] {
        &self.balances
    }

    /// The sum of every balance. It is a `u128` so that adding up `u64`
    /// balances does not overflow.
    pub fn total_supply(&self) -> u128 {
        let mut total = 0u128;
        for balance in self.balances {
            total += u128::from(balance);
        }
        total
    }

    fn balance_of(&self, account: usize) -> Result<u64, TransferError> {
        self.balances
            .get(account)
            .copied()
            .ok_or(TransferError::NoSuchAccount)
    }

    /// Reads both balances first, then writes both.
    ///
    /// BUG: if `from == to`, the second write replaces the first one, so the
    /// account ends up with `balance + amount`.
    pub fn transfer_naive(
        &mut self,
        from: usize,
        to: usize,
        amount: u64,
    ) -> Result<(), TransferError> {
        let from_balance = self.balance_of(from)?;
        let to_balance = self.balance_of(to)?;

        let new_from = from_balance
            .checked_sub(amount)
            .ok_or(TransferError::InsufficientFunds)?;
        let new_to = to_balance
            .checked_add(amount)
            .ok_or(TransferError::Overflow)?;

        self.balances[from] = new_from;
        self.balances[to] = new_to;
        Ok(())
    }

    /// The same code, except that a funded transfer to yourself does nothing.
    pub fn transfer_fixed(
        &mut self,
        from: usize,
        to: usize,
        amount: u64,
    ) -> Result<(), TransferError> {
        let from_balance = self.balance_of(from)?;
        let to_balance = self.balance_of(to)?;

        let new_from = from_balance
            .checked_sub(amount)
            .ok_or(TransferError::InsufficientFunds)?;
        if from == to {
            return Ok(());
        }
        let new_to = to_balance
            .checked_add(amount)
            .ok_or(TransferError::Overflow)?;

        self.balances[from] = new_from;
        self.balances[to] = new_to;
        Ok(())
    }
}

#[cfg(kani)]
mod proofs;
