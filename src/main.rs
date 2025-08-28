use bip39::{Language, Mnemonic, Seed};
use rand::rngs::OsRng;
use rand::RngCore;
use std::io::{self, Write};
use zcash_client_backend::encoding::{
    encode_extended_full_viewing_key, encode_extended_spending_key, encode_payment_address,
};
use zcash_primitives::zip32::{ChildIndex, ExtendedFullViewingKey, ExtendedSpendingKey};
use zcash_primitives::constants::{mainnet, testnet};

fn get_input(prompt: &str) -> String {
    print!("{}", prompt);
    io::stdout().flush().unwrap();
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn select_network() -> bool {
    loop {
        let input = get_input("Select network (1 for mainnet, 2 for testnet) [default: 1]: ");
        if input.is_empty() || input == "1" {
            println!("Selected: Mainnet");
            return true;
        } else if input == "2" {
            println!("Selected: Testnet");
            return false;
        } else {
            println!("Invalid selection. Please enter 1 or 2.");
        }
    }
}

fn get_custom_mnemonic() -> Option<Mnemonic> {
    println!("Enter your mnemonic phrase (12, 15, 18, 21, or 24 words):");
    let phrase = get_input("");

    match Mnemonic::validate(&phrase, Language::English) {
        Ok(()) => {
            println!("✓ Mnemonic phrase is valid!");
            Some(Mnemonic::from_phrase(&phrase, Language::English).unwrap())
        },
        Err(e) => {
            println!("✗ Error parsing mnemonic: {}", e);
            None
        }
    }
}

fn generate_entropy() -> [u8; 32] {
    let mut entropy = [0u8; 32];

    OsRng.fill_bytes(&mut entropy);

    entropy
}

fn get_custom_entropy() -> [u8; 32] {
    println!("Enter a strong random string for entropy (at least 32 characters):");

    let entropy_str = get_input("");

    if entropy_str.len() < 32 {
        println!("⚠ Warning: Entropy string is too short. Using system-generated entropy instead.");

        return generate_entropy();
    }

    let mut entropy = [0u8; 32];
    let bytes = entropy_str.as_bytes();

    for i in 0..32 {
        entropy[i] = bytes[i % bytes.len()];
    }

    let mut random_bytes = [0u8; 32];

    OsRng.fill_bytes(&mut random_bytes);

    for i in 0..32 {
        entropy[i] ^= random_bytes[i];
    }

    println!("✓ Custom entropy processed and strengthened with additional randomness.");

    entropy
}

fn generate_mnemonic(entropy: [u8; 32]) -> Mnemonic {
    println!("✓ Generated new random mnemonic.");

    Mnemonic::from_entropy(&entropy, Language::English).unwrap()
}

fn print_wallet_info(network_name: &str, phrase: &str, spending_key: &str, viewing_key: &str, address: &str) {
    println!(r#"
Network:
{}

Mnemonic Phrase:
{}

Spending Key:
{}

Viewing Key:
{}

Payment Address:
{}
"#, network_name, phrase, spending_key, viewing_key, address);
}

fn main() {
    println!("=========================================================");
    println!(r#"
    ███████╗░█████╗░░█████╗░░██████╗██╗░░██╗
    ╚════██║██╔══██╗██╔══██╗██╔════╝██║░░██║
    ░░███╔═╝██║░░╚═╝███████║╚█████╗░███████║
    ██╔══╝░░██║░░██╗██╔══██║░╚═══██╗██╔══██║
    ███████╗╚█████╔╝██║░░██║██████╔╝██║░░██║
    ╚══════╝░╚════╝░╚═╝░░╚═╝╚═════╝░╚═╝░░╚═╝
    "#);
    println!("=======================================================\n");
    println!("Welcome to the Zcash Wallet Generator!");

    let is_mainnet = select_network();

    let mnemonic = {
        let use_custom_mnemonic = get_input("\nDo you want to provide your own mnemonic phrase? (y/n) [default: n]: ")
            .to_lowercase() == "y";

        if use_custom_mnemonic {
            loop {
                if let Some(mnemonic) = get_custom_mnemonic() {
                    break mnemonic;
                }

                let retry = get_input("Do you want to try again? (y/n) [default: y]:");

                if retry.to_lowercase() == "n" {
                    println!("Generating a new mnemonic instead.");

                    break generate_mnemonic(generate_entropy());
                }
            }
        } else {
            let use_custom_entropy = get_input("\nDo you want to provide custom entropy string? (y/n) [default: n]: ")
                .to_lowercase() == "y";

            if use_custom_entropy {
                generate_mnemonic(get_custom_entropy())
            } else {
                generate_mnemonic(generate_entropy())
            }
        }
    };

    println!("\nGenerating wallet keys...");

    let phrase = mnemonic.phrase();
    let seed = Seed::new(&mnemonic, "");

    let master = ExtendedSpendingKey::master(seed.as_bytes());

    let coin_type = if is_mainnet {
        mainnet::COIN_TYPE
    } else {
        testnet::COIN_TYPE
    };

    let path = [
        ChildIndex::Hardened(32),
        ChildIndex::Hardened(coin_type),
        ChildIndex::Hardened(0),
    ];

    let extsk = ExtendedSpendingKey::from_path(&master, &path);

    let (hrp_sk, hrp_fvk, hrp_addr) = if is_mainnet {
        (
            mainnet::HRP_SAPLING_EXTENDED_SPENDING_KEY,
            mainnet::HRP_SAPLING_EXTENDED_FULL_VIEWING_KEY,
            mainnet::HRP_SAPLING_PAYMENT_ADDRESS,
        )
    } else {
        (
            testnet::HRP_SAPLING_EXTENDED_SPENDING_KEY,
            testnet::HRP_SAPLING_EXTENDED_FULL_VIEWING_KEY,
            testnet::HRP_SAPLING_PAYMENT_ADDRESS,
        )
    };

    let spending_key = encode_extended_spending_key(hrp_sk, &extsk);
    let fvk = ExtendedFullViewingKey::from(&extsk);
    let viewing_key = encode_extended_full_viewing_key(hrp_fvk, &fvk);
    let (_, payment_address) = extsk.default_address().unwrap();
    let address = encode_payment_address(hrp_addr, &payment_address);
    let network_name = if is_mainnet { "Mainnet" } else { "Testnet" };

    print_wallet_info(network_name, phrase, &spending_key, &viewing_key, &address);

    println!("⚠ WARNING: Keep these keys safe and secure!");
    println!("⚠ Anyone with access to your spending key or mnemonic phrase can spend your funds.");
    println!("⚠ It's recommended to store them offline in a secure location.");
}
