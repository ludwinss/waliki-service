#![allow(dead_code)]

use crate::product::domain::{
    entities::ProductVariant,
    value_objects::{ImageUuid, Name, ProductCode, ProductUuid, VarianKind},
};

pub struct Product {
    id: ProductUuid,
    code: ProductCode,
    name: Name,
    photo: Option<ImageUuid>,
    variant_kind: VarianKind,
    category: Option<String>,
    active: bool,
    variants: Vec<ProductVariant>,
}

impl Product {}
