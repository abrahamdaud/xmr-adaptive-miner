use monero::util::address::Address;
use std::str::FromStr;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum WalletError {
    #[error("Invalid Monero address: {0}")]
    Invalid(String),
}

/// Strict cryptographic validation before any mining starts.
/// Never accepts private keys or seeds.
pub fn validate_strict(addr: &str) -> Result<(), WalletError> {
    // Use the official monero crate — it already performs
    // Base58 decoding + Keccak-256 checksum + network byte checks.
    match Address::from_str(addr) {
        Ok(a) => {
            // Extra safety: only mainnet for now
            if a.network != monero::Network::Mainnet {
                return Err(WalletError::Invalid(
                    "Only mainnet addresses are currently supported".into(),
                ));
            }
            Ok(())
        }
        Err(e) => Err(WalletError::Invalid(e.to_string())),
    }
}
