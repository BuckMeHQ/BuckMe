use std::fmt;

use crate::domain::{error::CustomerError, model::Country};

const NATIONAL_ID_PRE: &str = "NID";
const PASSPORT_PRE: &str = "PAS";
const RESIDENCE_PERMIT_PRE: &str = "RCP";
const TAX_ID_PRE: &str = "TID";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Nid {
    NationalId { country: Country, value: String },
    Passport { country: Country, value: String },
    ResidencePermit { country: Country, value: String },
    TaxId { country: Country, value: String },
}

impl fmt::Display for Nid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (kind, country, value) = match self {
            Nid::NationalId { country, value } => (NATIONAL_ID_PRE, country, value),
            Nid::Passport { country, value } => (PASSPORT_PRE, country, value),
            Nid::ResidencePermit { country, value } => (RESIDENCE_PERMIT_PRE, country, value),
            Nid::TaxId { country, value } => (TAX_ID_PRE, country, value),
        };
        write!(f, "{kind}:{country}:{value}")
    }
}

impl TryFrom<String> for Nid {
    type Error = CustomerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let mut parts = value.splitn(3, ':');

        let (Some(kind), Some(country), Some(value)) = (parts.next(), parts.next(), parts.next())
        else {
            return Err(CustomerError::InvalidNid(value));
        };
        let country = Country::try_from(country.to_string())?;
        let (country, value) = (country.to_owned(), value.to_owned());

        match kind {
            NATIONAL_ID_PRE => Ok(Nid::NationalId { country, value }),
            PASSPORT_PRE => Ok(Nid::Passport { country, value }),
            RESIDENCE_PERMIT_PRE => Ok(Nid::ResidencePermit { country, value }),
            TAX_ID_PRE => Ok(Nid::TaxId { country, value }),
            _ => Err(CustomerError::InvalidNid(value)),
        }
    }
}
