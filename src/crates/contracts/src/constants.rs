use rust_decimal::{Decimal, dec};

pub const MIN_DEPOSIT_AMOUNT: Decimal = dec!(0.50);

pub const MIN_TRANSFER_AMOUNT: Decimal = dec!(0.50);

pub const MIN_WITHDRAWAL_AMOUNT: Decimal = dec!(0.50);

pub const ACCOUNT_KIND_CHECKING: &str = "checking";

pub const ACCOUNT_KIND_SAVINGS: &str = "savings";
