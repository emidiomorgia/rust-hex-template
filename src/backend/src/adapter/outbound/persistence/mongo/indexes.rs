//! Indici di MongoDB, equivalenti della migrazione: la creazione e' idempotente e si ripete a ogni avvio.

use mongodb::IndexModel;
use mongodb::bson::doc;
use mongodb::options::IndexOptions;

/// Indici della collection `supplier`, per entrambi i driver.
pub fn supplier_indexes() -> [IndexModel; 3] {
    let index = |field: &str, name: &str, unique: bool| {
        let options = IndexOptions::builder()
            .name(name.to_owned())
            .unique(unique.then_some(true))
            .build();
        IndexModel::builder()
            .keys(doc! {field: 1})
            .options(options)
            .build()
    };
    [
        index("code", "uk_supplier_code", true),
        index("country", "idx_supplier_country", false),
        index("categories", "idx_supplier_categories", false),
    ]
}
