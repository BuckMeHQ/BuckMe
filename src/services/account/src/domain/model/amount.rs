use rust_decimal::Decimal;

use buckme_contracts::constants::{MIN_DEPOSIT_AMOUNT, MIN_TRANSFER_AMOUNT, MIN_WITHDRAWAL_AMOUNT};

use crate::domain::error::{AccountError, Result, TransferError};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Amount(Decimal);

impl Amount {
    pub fn deposit(amount: Decimal) -> Result<Self> {
        if amount < MIN_DEPOSIT_AMOUNT {
            return Err(AccountError::DepositAmountTooLow(amount));
        }

        Ok(Self(amount))
    }

    pub fn withdrawal(amount: Decimal) -> Result<Self> {
        if amount < MIN_WITHDRAWAL_AMOUNT {
            return Err(AccountError::WithdrawAmountTooLow(amount));
        }

        Ok(Self(amount))
    }

    pub fn transfer(amount: Decimal) -> Result<Self> {
        if amount < MIN_TRANSFER_AMOUNT {
            return Err(AccountError::TransferError(
                TransferError::TransferAmountTooLow(amount),
            ));
        }

        Ok(Self(amount))
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::dec;

    use super::*;

    #[test]
    fn amounts_below_the_minimum_are_refused() {
        assert!(Amount::deposit(dec!(0.50)).is_err());
        assert!(Amount::withdrawal(dec!(0.50)).is_err());
        assert!(Amount::transfer(dec!(0.50)).is_err());
        assert!(Amount::deposit(dec!(0.51)).is_ok());
    }
}
