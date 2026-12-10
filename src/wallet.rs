use monero::util::address::Address;
use monero::Network;
use std::str::FromStr;
use thiserror::Error;
use tracing::info;

#[derive(Error, Debug)]
pub enum WalletError {
    #[error("Invalid Monero address format or checksum: {0}")]
    Invalid(String),
    #[error("Only mainnet addresses are supported in this version")]
    WrongNetwork,
}

/// Perform full cryptographic validation of a Monero address.
/// This is the last line of defence before any mining work begins.
/// The function never accepts or handles private keys / seed phrases.
pub fn validate_strict(addr: &str) -> Result<(), WalletError> {
    let parsed = Address::from_str(addr).map_err(|e| WalletError::Invalid(e.to_string()))?;

    if parsed.network != Network::Mainnet {
        return Err(WalletError::WrongNetwork);
    }

    // At this point the address has passed:
    // - Base58 alphabet check
    // - Correct length for its type
    // - Network byte
    // - Keccak-256 checksum
    info!("Address type validated and checksum verified");
    Ok(())
}
