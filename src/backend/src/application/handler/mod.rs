//! Handler degli integration event in arrivo da altri microservizi.

mod product_imported;
pub mod reactive;

pub use product_imported::ProductImportedHandler;
