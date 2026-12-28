use std::fmt;

use crate::domain::error::CustomerError;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Country {
    UnitedStates,
}

impl fmt::Display for Country {
    /// ISO-3166-1 A-3 Country Codes
    /// Refer: https://en.wikipedia.org/w/index.php?title=List_of_ISO_3166_country_codes&section=1#Current_ISO_3166_country_codes
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let iso = match self {
            Country::UnitedStates => "USA",
        };

        write!(f, "{iso}")
    }
}

impl TryFrom<String> for Country {
    type Error = CustomerError;

    fn try_from(value: String) -> Result<Self, Self::Error> {
        let country = match value.as_str() {
            "USA" => Country::UnitedStates,
            _ => return Err(CustomerError::InvalidCountry(value)),
        };

        Ok(country)
    }
}
