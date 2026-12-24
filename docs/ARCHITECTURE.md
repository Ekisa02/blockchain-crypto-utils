# Architecture

- src/keys.rs: Mnemonic + key derivation + address derivation + signing
- src/crypto.rs: Hashing helpers
- src/api.rs: Actix-Web HTTP API using tokio runtime
- src/bin/bc_utils_service.rs: Binary entry point

The crate is structured to be usable both as a library and as a lightweight microservice.
