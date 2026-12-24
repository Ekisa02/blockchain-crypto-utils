# blockchain-crypto-utils

Compact Rust crate and HTTP microservice providing blockchain and crypto utilities:

- Key and mnemonic seed generation (BIP39 compatible)
- Ed25519 keypair generation and signature/verification
- SHA-256, RIPEMD-160, and double-hash helpers
- Simple address derivation (SHA256 -> RIPEMD160 -> hex)
- Minimal Actix-Web HTTP API exposing endpoints for keygen, sign, verify, and hash

Quickstart

1. Build and run:

   cargo run --bin bc_utils_service

2. Example requests:

   POST /v1/keygen -> { "mnemonic": "..." }
   POST /v1/sign -> { "private_key": "...", "message": "..." }

License: MIT
