# Usage

- Run the HTTP service: cargo run --bin bc_utils_service
- Key generation: POST /v1/keygen
- Sign: POST /v1/sign with JSON { "private_key": "hex32", "message": "..." }
- Verify: POST /v1/verify with JSON { "public_key": "hex32", "message": "...", "signature": "hex64" }

Note: This toolkit is illustrative and omits production considerations such as secure key storage, hardened derivation, and input rate-limiting.
