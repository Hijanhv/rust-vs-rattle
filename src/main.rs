use rust_vs_rattle::Ledger;

fn main() {
    let start = [100, 50, 0];
    let mut naive = Ledger::new(start);
    let mut fixed = Ledger::new(start);

    naive.transfer_naive(0, 0, 30).expect("funded transfer");
    fixed.transfer_fixed(0, 0, 30).expect("funded transfer");

    println!("account 0 sends 30 tokens to itself");
    println!("before: {start:?}  total 150");
    println!(
        "naive:  {:?}  total {}",
        naive.balances(),
        naive.total_supply()
    );
    println!(
        "fixed:  {:?}  total {}",
        fixed.balances(),
        fixed.total_supply()
    );
}
