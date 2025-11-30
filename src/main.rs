use litesvm::LiteSVM;
use solana_keypair::Keypair;
use solana_message::Message;
use solana_pubkey::Pubkey;
use solana_signer::Signer;
use solana_system_interface::instruction::transfer;
use solana_transaction::Transaction;
use log::info;
use pretty_env_logger;

fn main() {
    pretty_env_logger::init();

    info!("Creating keypairs and accounts");
    let from_keypair = Keypair::new();
    let from = from_keypair.pubkey();
    let to = Pubkey::new_unique();
    info!("From pubkey: {}", from);
    info!("To pubkey: {}", to);

    info!("Initializing LiteSVM and performing airdrop");
    let mut svm = LiteSVM::new();
    svm.airdrop(&from, 10_000).unwrap();
    let from_after_airdrop = svm.get_account(&from).unwrap();
    info!("After airdrop - from balance: {}", from_after_airdrop.lamports);

    info!("Creating transfer instruction");
    let instruction = transfer(&from, &to, 64);

    info!("Building and sending transaction");
    let message = Message::new(&[instruction], Some(&from));
    info!("Message recent_blockhash: {}", svm.latest_blockhash());
    let tx = Transaction::new(
        &[&from_keypair],
        message,
        svm.latest_blockhash(),
    );
    info!("Transaction created, sending...");
    svm.send_transaction(tx).unwrap();
    info!("Transaction confirmed");

    info!("Fetching post-transaction account states");
    let from_account = svm.get_account(&from);
    let to_account = svm.get_account(&to);
    info!(
        "From balance after transfer: {}",
        from_account.as_ref().unwrap().lamports
    );
    info!(
        "To balance after transfer: {}",
        to_account.as_ref().unwrap().lamports
    );

    assert_eq!(from_account.unwrap().lamports, 4936);
    assert_eq!(to_account.unwrap().lamports, 64);
    info!("Assertions passed, test succeeded");
}
