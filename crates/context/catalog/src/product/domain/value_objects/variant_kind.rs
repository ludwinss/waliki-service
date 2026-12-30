#![allow(dead_code)]

#[derive(Debug, PartialEq, Clone)]
pub enum VariantKind {
    SizeLetter,
    SizeNumber,
    Volume,
    Color,
    Presentation,
    Weight,
    Unique,
}
