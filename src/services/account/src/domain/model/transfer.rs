use ulid::Ulid;

use crate::domain::error::TransferError;
use crate::domain::model::amount::Amount;

/// A transfer another service asked for.
#[derive(Debug, Clone)]
pub struct TransferOrder {
    pub transfer_id: Ulid,
    pub from_account: Ulid,
    pub to_account: Ulid,
    pub amount: Amount,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TransferOutcome {
    Applied,
    /// A redelivered order that was handled before.
    AlreadyApplied,
    Rejected(TransferError),
}

impl From<TransferError> for TransferOutcome {
    fn from(rejection: TransferError) -> Self {
        TransferOutcome::Rejected(rejection)
    }
}
