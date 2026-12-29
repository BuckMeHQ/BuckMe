use std::{fmt::Display, str::FromStr};

use buckme_contracts::constants::{ACCOUNT_KIND_CHECKING, ACCOUNT_KIND_SAVINGS};
use rust_decimal::{Decimal, dec};
use ulid::Ulid;

use crate::domain::error::AccountError;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AccountKind {
    Checking,
    Savings,
}

impl Display for AccountKind {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let text = match self {
            AccountKind::Checking => ACCOUNT_KIND_CHECKING,
            AccountKind::Savings => ACCOUNT_KIND_SAVINGS,
        };

        write!(f, "{text}")
    }
}

impl FromStr for AccountKind {
    type Err = AccountError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_ascii_lowercase().trim() {
            ACCOUNT_KIND_CHECKING => Ok(AccountKind::Checking),
            ACCOUNT_KIND_SAVINGS => Ok(AccountKind::Savings),
            _ => Err(AccountError::InvalidAccountKind(s.to_string())),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Account {
    pub id: Ulid,
    pub customer_id: Ulid,
    pub kind: AccountKind,
    pub balance: Decimal,
}

impl Account {
    /// Only savings accounts have a goal.
    pub fn goal(&self) -> Option<Goal> {
        match self.kind {
            AccountKind::Savings => Some(self.balance.into()),
            AccountKind::Checking => None,
        }
    }
}

#[derive(Clone, Debug, Copy)]
pub enum Goal {
    BuckinBroke,
    BuckMeDry,
    BuckMeGold,
    BuckMePremium,
    RichAsBuck,
    FinalOffshoreTier,
}

impl From<Decimal> for Goal {
    fn from(value: Decimal) -> Self {
        match value {
            b if b <= dec!(5_000) => Goal::BuckinBroke,
            b if b <= dec!(10_000) => Goal::BuckMeDry,
            b if b <= dec!(500_000) => Goal::BuckMeGold,
            b if b <= dec!(1_000_000) => Goal::BuckMePremium,
            b if b <= dec!(2_000_000) => Goal::RichAsBuck,
            _ => Goal::FinalOffshoreTier,
        }
    }
}

impl From<Goal> for Decimal {
    fn from(value: Goal) -> Self {
        match value {
            Goal::BuckinBroke => dec!(5_000.0),
            Goal::BuckMeDry => dec!(10_000.0),
            Goal::BuckMeGold => dec!(100_000.0),
            Goal::BuckMePremium => dec!(500_000.0),
            Goal::RichAsBuck => dec!(1_000_000.0),
            Goal::FinalOffshoreTier => dec!(2_000_000.),
        }
    }
}

impl FromStr for Goal {
    type Err = String;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "buckin-broke" => Ok(Goal::BuckinBroke),
            "buck-me-dry" => Ok(Goal::BuckMeDry),
            "buck-me-gold" => Ok(Goal::BuckMeGold),
            "buck-me-premium" => Ok(Goal::BuckMePremium),
            "rich-as-buck" => Ok(Goal::RichAsBuck),
            "final-offshore-tier" => Ok(Goal::FinalOffshoreTier),
            _ => Err(String::from(
                "The provided string doesn't match a valid Goal",
            )),
        }
    }
}

impl Display for Goal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Goal::BuckinBroke => write!(f, "buckin-broke"),
            Goal::BuckMeDry => write!(f, "buck-me-dry"),
            Goal::BuckMeGold => write!(f, "buck-me-gold"),
            Goal::BuckMePremium => write!(f, "buck-me-premium"),
            Goal::RichAsBuck => write!(f, "rich-as-buck"),
            Goal::FinalOffshoreTier => write!(f, "final-offshore-tier"),
        }
    }
}
