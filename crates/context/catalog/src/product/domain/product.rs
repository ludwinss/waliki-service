#![allow(dead_code)]
use crate::product::domain::image_uuid::ImageUuid;

use super::name::Name;
use super::product_code::ProductCode;

pub struct Product {
    code: ProductCode,
    name: Name,
    photo: Option<ImageUuid>,
}
