use ulid::Ulid;

use crate::domain::error::{AccountError, Result};
use crate::domain::{model::account::Account, repository::AccountRepository};
pub struct AccountService<R> {
    accounts: R,
}

impl<R: AccountRepository> AccountService<R> {
    pub fn new(accounts: R) -> Self {
        Self { accounts }
    }

    pub async fn get(&self, id: Ulid) -> Result<Account> {
        self.accounts.find(id).await?.ok_or(AccountError::NotFound)
    }
}
