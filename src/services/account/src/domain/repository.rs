use async_trait::async_trait;
use ulid::Ulid;

use crate::domain::model::transfer::{TransferOrder, TransferOutcome};

use super::error::Result;
use super::model::account::Account;
use super::model::amount::Amount;

#[async_trait]
pub trait AccountRepository: Send + Sync + 'static {
    async fn find(&self, id: Ulid) -> Result<Option<Account>>;

    async fn find_siblings(&self, id: Ulid) -> Result<Vec<Account>>;

    async fn find_by_customer(&self, customer_id: Ulid) -> Result<Vec<Account>>;

    async fn count_by_customer(&self, customer_id: Ulid) -> Result<i64>;

    async fn insert(&self, account: &Account) -> Result<()>;

    async fn debit_checking(&self, id: Ulid, amount: Amount) -> Result<Account>;

    async fn credit(&self, id: &str, amount: Amount) -> Result<Option<Account>>;

    /// Moves money between two accounts, all or nothing, and remembers the
    /// transfer id so a redelivery is reported as `AlreadyApplied`.
    async fn apply_transfer(&self, order: &TransferOrder) -> Result<TransferOutcome>;
}
