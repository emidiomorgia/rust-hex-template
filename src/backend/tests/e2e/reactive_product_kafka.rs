//! Porting di `ReactiveProductKafkaE2ETest`: topic dedicati, consumer, handler e publisher reattivi, SQLx.
//! Stessi scenari di `product_kafka`, stessi esiti.

use crate::product_kafka::Stack;

const STACK: Stack = Stack {
    path: "/api/v1/reactive/products",
    in_topic: "pim.product-imported.reactive.v1",
    out_topic: "catalog.product-created.reactive.v1",
    dlq_topic: "pim.product-imported.reactive.v1.dlq",
};

#[tokio::test]
async fn imported_event_creates_product_and_emits_product_created() {
    STACK
        .imported_event_creates_product_and_emits_product_created()
        .await;
}

#[tokio::test]
async fn same_sku_imported_twice_creates_a_single_product() {
    STACK
        .same_sku_imported_twice_creates_a_single_product()
        .await;
}

#[tokio::test]
async fn rest_creation_emits_product_created_keyed_by_sku() {
    STACK
        .rest_creation_emits_product_created_keyed_by_sku()
        .await;
}

#[tokio::test]
async fn duplicate_rest_creation_does_not_emit_a_second_event() {
    STACK
        .duplicate_rest_creation_does_not_emit_a_second_event()
        .await;
}

#[tokio::test]
async fn invalid_event_goes_to_dead_letter_queue() {
    STACK.invalid_event_goes_to_dead_letter_queue().await;
}

#[tokio::test]
async fn malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer() {
    STACK
        .malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer()
        .await;
}
