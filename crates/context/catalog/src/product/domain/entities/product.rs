#![allow(dead_code)]

use crate::product::domain::value_objects::{ImageUuid, Name, ProductCode};

pub struct Product {
    code: ProductCode,
    name: Name,
    photo: Option<ImageUuid>,
}
