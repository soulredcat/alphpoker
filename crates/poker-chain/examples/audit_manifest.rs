use poker_chain::{
    Amount, ChainAuditManifest, PlayerId, SettlementInstruction, WalletAddress,
    plan_buy_in_lock, plan_cash_out_withdrawal, plan_settlement_release,
};

fn main() {
    let manifest = ChainAuditManifest::sample();
    let contract_set = manifest.contract_set();

    let buy_in = plan_buy_in_lock(
        &manifest,
        PlayerId::from("player-1"),
        Amount::new(500),
        "deposit-01",
        "op-join-01",
    )
    .unwrap();

    let settlement = plan_settlement_release(
        &manifest,
        SettlementInstruction {
            release_id: "release-14-01".to_owned(),
            hand_number: 14,
            player_id: PlayerId::from("player-2"),
            recipient_address: WalletAddress::from("1SettlementRecipientExample"),
            amount: Amount::new(275),
        },
        "op-settle-14",
        1,
    )
    .unwrap();

    let cash_out = plan_cash_out_withdrawal(
        &manifest,
        PlayerId::from("player-3"),
        WalletAddress::from("1CashOutRecipientExample"),
        Amount::new(120),
        "withdrawal-03",
        "op-cashout-03",
    )
    .unwrap();

    println!("Manifest:\n{manifest:#?}\n");
    println!("Contract targets:\n{contract_set:#?}\n");
    println!("Planned buy-in intent:\n{buy_in:#?}\n");
    println!("Planned settlement intent:\n{settlement:#?}\n");
    println!("Planned cash-out intent:\n{cash_out:#?}\n");
}