#![allow(dead_code)]

use std::collections::HashSet;

use shared::DomainError;

use crate::product::domain::{
    entities::Variant,
    value_objects::{ImageUuid, Name, ProductCode, ProductUuid, VariantKind},
};

pub struct Product {
    id: ProductUuid,
    code: ProductCode,
    name: Name,
    photo: Option<ImageUuid>,
    variant_kind: VariantKind,
    category: Option<String>,
    active: bool,
    variants: Vec<Variant>,
}

#[derive(Debug, PartialEq)]
pub enum ProductError {
    NoVariants,
    DuplicateVariantLabel,
    NoActiveVariants,
    InvalidCategory,
}

impl Product {
    fn ensure_has_variants(variants: &[Variant]) -> Result<(), ProductError> {
        if variants.is_empty() {
            return Err(ProductError::NoVariants);
        }

        Ok(())
    }

    fn ensure_unique_variant_label(variants: &[Variant]) -> Result<(), ProductError> {
        let mut memo: HashSet<&str> = HashSet::new();

        for variant in variants {
            let label = variant.label();
            let inserted = memo.insert(label.value());

            if !inserted {
                return Err(ProductError::DuplicateVariantLabel);
            }
        }

        Ok(())
    }

    fn ensure_at_least_one_active_variant(variants: &[Variant]) -> Result<(), ProductError> {
        let mut one_is_active = false;
        for variant in variants {
            if variant.is_active() {
                one_is_active = true;
            }
        }

        if !one_is_active {
            return Err(ProductError::NoActiveVariants);
        }

        Ok(())
    }

    fn ensure_valid_category(
        category: Option<&str>,
        allowed_categories: &[String],
    ) -> Result<(), ProductError> {
        if category.is_none() {
            return Ok(());
        }

        for allow_category in allowed_categories {
            if allow_category == category.unwrap() {
                return Ok(());
            }
        }

        Err(ProductError::InvalidCategory)
    }
}

impl std::fmt::Display for ProductError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoVariants => write!(f, "Product must have at least one variant"),
            Self::DuplicateVariantLabel => {
                write!(f, "Product cannot have duplicate variant labels")
            }
            Self::NoActiveVariants => write!(f, "Product must have at least one active variant"),
            Self::InvalidCategory => {
                write!(f, "Product category must belong to the venture categories")
            }
        }
    }
}

impl std::error::Error for ProductError {}

impl DomainError for ProductError {
    fn code(&self) -> &'static str {
        match self {
            Self::NoVariants => "PRODUCT::NO_VARIANTS",
            Self::DuplicateVariantLabel => "PRODUCT::DUPLICATE_VARIANT_LABEL",
            Self::NoActiveVariants => "PRODUCT::NO_ACTIVE_VARIANTS",
            Self::InvalidCategory => "PRODUCT::INVALID_CATEGORY",
        }
    }
}

#[cfg(test)]
mod tests {
    use rust_decimal::Decimal;
    use shared::money::{Currency, Money};

    use crate::product::domain::value_objects::{VariantLabel, VariantUuid};

    use super::*;

    #[test]
    fn should_reject_product_without_variants() {
        let result = Product::ensure_has_variants(&[]);

        assert_eq!(result, Err(ProductError::NoVariants));
    }

    #[test]
    fn should_reject_duplicate_variant_labels() {
        let variants = vec![
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("S").expect("S should be a valid label"),
                Money::new(Decimal::ZERO, Currency::Bob).expect(""),
                true,
            ),
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("s ").expect("Label with surrounding whitespace should be valid"),
                Money::new(Decimal::ZERO, Currency::Bob).expect("Zero should be a valid price"),
                true,
            ),
        ];

        assert_eq!(
            Product::ensure_unique_variant_label(&variants),
            Err(ProductError::DuplicateVariantLabel)
        );
    }

    #[test]
    fn should_reject_product_without_active_variants() {
        let variants = vec![
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("S").expect("S should be a valid label"),
                Money::new(Decimal::ZERO, Currency::Bob).expect(""),
                false,
            ),
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("M ").expect("Label with surrounding whitespace should be valid"),
                Money::new(Decimal::ZERO, Currency::Bob).expect("Zero should be a valid price"),
                false,
            ),
        ];

        assert_eq!(
            Product::ensure_at_least_one_active_variant(&variants),
            Err(ProductError::NoActiveVariants)
        );
    }
    #[test]
    fn should_accept_product_with_one_active_variant() {
        let variants = vec![
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("S").expect("S should be a valid label"),
                Money::new(Decimal::ZERO, Currency::Bob).expect(""),
                true,
            ),
            Variant::new(
                VariantUuid::new(),
                VariantLabel::new("M ").expect("Label with surrounding whitespace should be valid"),
                Money::new(Decimal::ZERO, Currency::Bob).expect("Zero should be a valid price"),
                false,
            ),
        ];

        assert_eq!(
            Product::ensure_at_least_one_active_variant(&variants),
            Ok(())
        );
    }
    #[test]
    fn should_reject_category_not_allowed() {
        let result = Product::ensure_valid_category(
            Some("ALIMENTOS"),
            &["ROPA".to_string(), "CALZADO".to_string()],
        );

        assert_eq!(result, Err(ProductError::InvalidCategory));
    }
    #[test]
    fn should_accept_allowed_category() {
        let result = Product::ensure_valid_category(
            Some("ROPA"),
            &["ROPA".to_string(), "CALZADO".to_string()],
        );

        assert_eq!(result, Ok(()));
    }
    #[test]
    fn should_accept_product_without_category() {
        let result =
            Product::ensure_valid_category(None, &["ROPA".to_string(), "CALZADO".to_string()]);

        assert_eq!(result, Ok(()));
    }
}
