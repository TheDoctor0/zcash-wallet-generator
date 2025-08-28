# Zcash Wallet Generator

A command-line tool written in Rust that generates Zcash wallet keys with interactive options for customization.

## Features

- ✨ Generate Zcash wallets for both Mainnet and Testnet
- 🔐 Create wallets using system-generated randomness
- 🔑 Import existing mnemonic phrases
- 🎲 Provide custom entropy for key generation
- 🛡️ Security-focused implementation

## Usage

### Prerequisites

- Rust and Cargo (1.50.0 or later)
- Git

### Steps

#### Clone the repository
```
git clone https://github.com/TheDoctor9/zcash-wallet-generator.git
```

#### Build and run project
```
cd zcash-wallet-generator
cargo build --release
cargo run --release
```

#### Follow the interactive prompts to:

- Select network (Mainnet or Testnet)
- Choose to use a custom mnemonic or generate a new one
- Optionally provide custom entropy

## Security Considerations

- Never share your spending key or mnemonic phrase with anyone
- For maximum security, you can run this tool offline on air-gapped computer
- Always verify the address before sending funds
