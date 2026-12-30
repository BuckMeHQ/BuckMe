use rust_decimal::Decimal;
use thiserror::Error;
use ulid::Ulid;

pub type Result<T> = std::result::Result<T, AccountError>;

#[derive(Debug, Error)]
pub enum AccountError {
    #[error("Account not found")]
    NotFound,
    #[error("The `AccountKind` {0} is not valid")]
    InvalidAccountKind(String),
    #[error("The amount: {0} is too low for deposit")]
    DepositAmountTooLow(Decimal),
    #[error("The amount: {0} is too low for withdraw")]
    WithdrawAmountTooLow(Decimal),
    #[error("{0}")]
    TransferError(TransferError),
}

#[derive(Clone, Debug, Error, PartialEq, Eq)]
pub enum TransferError {
    #[error("The amount: {0} is too low for transfer")]
    TransferAmountTooLow(Decimal),
    #[error("Cannot transfer from/to the same account. Account ID: {0}")]
    TransferSameAccount(Ulid),
    #[error("Insufficient funds in account {0}")]
    InsufficientFunds(Ulid),
    #[error("Account {0} used as recipient, doesn't exists")]
    UnknownRecipient(Ulid),
}
