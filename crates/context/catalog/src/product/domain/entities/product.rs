#![allow(dead_code)]

use crate::product::domain::value_objects::{ImageUuid, Name, ProductCode, ProductUuid};

pub struct Product {
    id: ProductUuid,
    code: ProductCode,
    name: Name,
    photo: Option<ImageUuid>,
}
