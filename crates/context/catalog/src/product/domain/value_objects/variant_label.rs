#![allow(dead_code)]

use core::fmt;

use shared::DomainError;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct VariantLabel {
    value: String,
}

#[derive(Debug, PartialEq, Eq)]
pub enum VariantLabelError {
    Empty,
}

impl VariantLabel {
    pub fn new(value: &str) -> Result<Self, VariantLabelError> {
        let normalized_value = Self::normalize(value);

        Self::ensure_not_empty(&normalized_value)?;

        Ok(Self {
            value: normalized_value,
        })
    }

    pub fn value(&self) -> &str {
        &self.value
    }

    fn ensure_not_empty(value: &str) -> Result<(), VariantLabelError> {
        if value.is_empty() {
            return Err(VariantLabelError::Empty);
        }

        Ok(())
    }

    fn normalize(value: &str) -> String {
        value
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
            .to_uppercase()
    }
}

impl fmt::Display for VariantLabelError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            VariantLabelError::Empty => write!(f, "Variant label cannot be empty"),
        }
    }
}

impl std::error::Error for VariantLabelError {}

impl DomainError for VariantLabelError {
    fn code(&self) -> &'static str {
        match self {
            VariantLabelError::Empty => "VARIANT_LABEL::EMPTY",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn should_reject_empty_label() {
        let result = VariantLabel::new("   ");

        assert_eq!(result, Err(VariantLabelError::Empty));
    }

    #[test]
    fn should_trim_leading_and_trailing_whitespace() {
        let result = VariantLabel::new(" xl ");

        assert_eq!("XL", result.unwrap().value.as_str());
    }

    #[test]
    fn should_normalize_internal_whitespace() {
        let result = VariantLabel::new(" extra   large ");

        assert_eq!("EXTRA LARGE", result.unwrap().value.as_str());
    }
}
