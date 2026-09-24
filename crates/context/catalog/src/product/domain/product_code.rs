#![allow(dead_code)]
use shared::DomainError;

pub struct ProductCode {
    value: String,
}

#[derive(Debug)]
pub enum ProductCodeErr {
    Invalid,
}

const CODE_REGEX: &str = r"^COD-\d{1,32}$";

impl ProductCode {
    pub fn new(value: String) -> Result<Self, ProductCodeErr> {
        Self::ensure_valid_format(value.as_str())?;
        Ok(ProductCode { value })
    }

    fn ensure_valid_format(value: &str) -> Result<(), ProductCodeErr> {
        let regex = regex::Regex::new(CODE_REGEX).unwrap();

        if !regex.is_match(value) {
            return Err(ProductCodeErr::Invalid);
        }

        Ok(())
    }
}

impl std::fmt::Display for ProductCodeErr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Invalid => write!(f, "Invalid product code format"),
        }
    }
}

impl std::error::Error for ProductCodeErr {}

impl DomainError for ProductCodeErr {
    fn code(&self) -> &'static str {
        match self {
            ProductCodeErr::Invalid => "PRODUCT_CODE::INVALID",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn product_code_is_valid_format() {
        let result = ProductCode::new("COD-001".to_string());

        assert!(result.is_ok());
    }

    #[test]
    fn product_code_is_invalid_format() {
        let result = ProductCode::new("123".to_string());

        assert!(result.is_err());
    }
}
