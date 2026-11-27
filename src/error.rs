use std::fmt;

pub type Result<T> = std::result::Result<T, CoheronError>;

/// Errors returned when a belief or fusion input violates an API invariant.
#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub enum CoheronError {
    EmptyBeliefs,
    EmptyCategories,
    DimensionMismatch {
        parameter: &'static str,
        expected: usize,
        actual: usize,
    },
    InvalidValue {
        parameter: &'static str,
        value: f64,
    },
    CategoryOutOfRange {
        category: usize,
        category_count: usize,
    },
}

impl fmt::Display for CoheronError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyBeliefs => formatter.write_str("fusion requires at least one belief"),
            Self::EmptyCategories => {
                formatter.write_str("a Dirichlet belief requires at least one category")
            }
            Self::DimensionMismatch {
                parameter,
                expected,
                actual,
            } => write!(
                formatter,
                "{parameter} has dimension {actual}; expected {expected}"
            ),
            Self::InvalidValue { parameter, value } => {
                write!(formatter, "{parameter} must be valid, but received {value}")
            }
            Self::CategoryOutOfRange {
                category,
                category_count,
            } => write!(
                formatter,
                "category {category} is out of range for {category_count} categories"
            ),
        }
    }
}

impl std::error::Error for CoheronError {}

pub(crate) fn finite(parameter: &'static str, value: f64) -> Result<()> {
    if value.is_finite() {
        Ok(())
    } else {
        Err(CoheronError::InvalidValue { parameter, value })
    }
}

pub(crate) fn positive(parameter: &'static str, value: f64) -> Result<()> {
    if value.is_finite() && value > 0.0 {
        Ok(())
    } else {
        Err(CoheronError::InvalidValue { parameter, value })
    }
}

pub(crate) fn non_negative(parameter: &'static str, value: f64) -> Result<()> {
    if value.is_finite() && value >= 0.0 {
        Ok(())
    } else {
        Err(CoheronError::InvalidValue { parameter, value })
    }
}
