# Matrice dei test

Ogni test dell'originale ha una riga. Stato: `da fare`, `scritto` (compila ma non eseguito), `passa`.
Il test Rust mantiene lo stesso nome (in snake_case). La colonna *Adattamento* si compila solo se il test non è una traduzione diretta.

Totale: 361 test Java, 25 test frontend.


## Change 001 (6 test)

### `e2e/HealthAndOpenApiE2ETest.java` (6)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `liveness_is_up` | `e2e::health_and_open_api` | passa | path `/health` |
| `readiness_includes_database` | `e2e::health_and_open_api` | passa | path `/health` |
| `readiness_includes_mongodb` | `e2e::health_and_open_api` | passa | path `/health` |
| `readiness_includes_kafka` | `e2e::health_and_open_api` | passa | path `/health`; passa con la 007 |
| `startup_is_up` | `e2e::health_and_open_api` | passa | path `/health` |
| `openapi_document_describes_products_and_suppliers_api` | `e2e::health_and_open_api` | passa | path `/openapi.json`; passa con la 008 |


## Change 002 (70 test)

### `adapter/in/rest/mapper/ProductRestMapperTest.java` (4)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `search_request_to_query_normalizes_blank_filters_and_direction` | `lib::adapter::inbound::rest::product::mapper::tests` | passa | |
| `create_request_to_command_trims_text` | `lib::adapter::inbound::rest::product::mapper::tests` | passa | |
| `patch_request_keeps_nulls` | `lib::adapter::inbound::rest::product::mapper::tests` | passa | |
| `page_result_to_paged_response` | `lib::adapter::inbound::rest::product::mapper::tests` | passa | |

### `adapter/out/persistence/jpa/ProductPersistenceAdapterTest.java` (16)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `save_insert_assigns_id_and_persists_all_fields` | `database::product_persistence_adapter` | passa | |
| `save_update_overwrites_fields_and_keeps_created_at` | `database::product_persistence_adapter` | passa | |
| `save_update_of_missing_product_throws` | `database::product_persistence_adapter` | passa | |
| `save_duplicate_sku_violates_unique_constraint` | `database::product_persistence_adapter` | passa | |
| `find_missing_returns_empty` | `database::product_persistence_adapter` | passa | |
| `exists_by_sku` | `database::product_persistence_adapter` | passa | |
| `delete_existing_and_missing` | `database::product_persistence_adapter` | passa | |
| `search_category_only_returns_all_products_of_category` | `database::product_persistence_adapter` | passa | |
| `search_category_match_is_case_insensitive` | `database::product_persistence_adapter` | passa | |
| `search_name_filter_is_case_insensitive_contains` | `database::product_persistence_adapter` | passa | |
| `search_price_range_is_inclusive` | `database::product_persistence_adapter` | passa | |
| `search_active_filter` | `database::product_persistence_adapter` | passa | |
| `search_combined_filters_sorted_by_price_desc` | `database::product_persistence_adapter` | passa | |
| `search_paginates_with_total_count` | `database::product_persistence_adapter` | passa | |
| `search_unknown_sort_field_falls_back_to_id` | `database::product_persistence_adapter` | passa | |
| `search_no_match_returns_empty_page` | `database::product_persistence_adapter` | passa | |

### `adapter/out/persistence/jpa/ProductPersistenceAdapterUnitTest.java` (14)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `without_criteria_uses_find_all` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `all_criteria_build_hql_conditions_and_parameters` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `single_criterion_produces_single_condition` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `desc_direction_on_whitelisted_field` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `unknown_sort_field_falls_back_to_id` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `applies_page_and_maps_rows_with_total` | `lib::adapter::outbound::persistence::postgres::diesel::product::tests::search` | passa | |
| `insert_persists_new_entity_and_returns_generated_id` | `database::product_persistence_adapter::unit::save` | passa | |
| `update_copies_state_on_managed_entity_and_keeps_created_at` | `database::product_persistence_adapter::unit::save` | passa | |
| `update_of_missing_entity_throws_and_does_not_flush` | `database::product_persistence_adapter::unit::save` | passa | |
| `find_by_id_maps_entity` | `database::product_persistence_adapter::unit::lookup` | passa | |
| `find_by_id_missing_returns_empty` | `database::product_persistence_adapter::unit::lookup` | passa | |
| `exists_by_sku_counts_matching_rows` | `database::product_persistence_adapter::unit::lookup` | passa | |
| `delete_by_id_delegates_result` | `database::product_persistence_adapter::unit::lookup` | passa | |
| `entity_without_description_maps_to_null` | `database::product_persistence_adapter::unit::lookup` | passa | |

### `adapter/out/persistence/jpa/ProductQueriesTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `no_criteria_gives_empty_where` | `lib::adapter::outbound::persistence::postgres::diesel::product::queries::tests` | passa | |
| `all_criteria_in_and_with_lowercase_text` | `lib::adapter::outbound::persistence::postgres::diesel::product::queries::tests` | passa | |
| `sort_uses_whitelist_and_id_as_tiebreaker` | `lib::adapter::outbound::persistence::postgres::diesel::product::queries::tests` | passa | |
| `missing_sort_field_falls_back_to_id` | `lib::adapter::outbound::persistence::postgres::diesel::product::queries::tests` | passa | |
| `unknown_sort_field_falls_back_to_id` | `lib::adapter::outbound::persistence::postgres::diesel::product::queries::tests` | passa | |

### `adapter/out/persistence/jpa/mapper/ProductEntityMapperTest.java` (2)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `copy_to_new_entity_and_back` | `lib::adapter::outbound::persistence::postgres::diesel::product::row::tests` | passa | |
| `copy_to_existing_entity_preserves_id_and_created_at` | `lib::adapter::outbound::persistence::postgres::diesel::product::row::tests` | passa | |

### `application/service/ProductApplicationServiceTest.java` (17)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `assigns_id_and_timestamps` | `lib::application::service::product::tests::create` | passa | |
| `rejects_duplicate_sku` | `lib::application::service::product::tests::create` | passa | |
| `publishes_created_event_with_persisted_product` | `lib::application::service::product::tests::create` | passa | |
| `replace_patch_and_delete_do_not_publish` | `lib::application::service::product::tests::integration_event` | passa | |
| `returns_existing_product` | `lib::application::service::product::tests::get_by_id` | passa | |
| `throws_when_missing` | `lib::application::service::product::tests::delete` | passa | |
| `overwrites_all_fields_and_updates_timestamp` | `lib::application::service::product::tests::replace` | passa | |
| `keeping_own_sku_is_allowed` | `lib::application::service::product::tests::replace` | passa | |
| `rejects_sku_of_another_product` | `lib::application::service::product::tests::patch` | passa | |
| `throws_when_missing` | `lib::application::service::product::tests::get_by_id` | passa | |
| `changes_only_provided_fields` | `lib::application::service::product::tests::patch` | passa | |
| `rejects_sku_of_another_product` | `lib::application::service::product::tests::replace` | passa | |
| `removes_product` | `lib::application::service::product::tests::delete` | passa | |
| `throws_when_missing` | `lib::application::service::product::tests::replace` | passa | |
| `filters_by_name_category_price_and_active` | `lib::application::service::product::tests::search` | passa | |
| `paginates` | `lib::application::service::product::tests::search` | passa | |
| `empty_result` | `lib::application::service::product::tests::search` | passa | |

### `e2e/ProductResourceE2ETest.java` (12)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `post_creates_product_and_returns_location` | `e2e::product_resource` | passa | |
| `post_with_invalid_body_returns_400` | `e2e::product_resource` | passa | |
| `post_with_duplicate_sku_returns_409` | `e2e::product_resource` | passa | |
| `get_by_id_returns_product` | `e2e::product_resource` | passa | |
| `get_by_id_missing_returns_404` | `e2e::product_resource` | passa | |
| `get_collection_applies_filters_sort_and_paging` | `e2e::product_resource` | passa | |
| `get_collection_with_invalid_paging_returns_400` | `e2e::product_resource` | passa | |
| `put_replaces_all_fields` | `e2e::product_resource` | passa | |
| `put_missing_returns_404` | `e2e::product_resource` | passa | |
| `patch_changes_only_provided_fields` | `e2e::product_resource` | passa | |
| `patch_with_invalid_value_returns_400` | `e2e::product_resource` | passa | |
| `delete_removes_product` | `e2e::product_resource` | passa | |


## Change 003 (48 test)

### `adapter/out/persistence/jpa/reactive/ReactiveProductPersistenceAdapterTest.java` (7)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `save_insert_assigns_id_and_find_reads_it_back` | `database::reactive_product_persistence_adapter` | passa | |
| `save_update_changes_fields_and_keeps_created_at` | `database::reactive_product_persistence_adapter` | passa | |
| `save_of_missing_id_fails` | `database::reactive_product_persistence_adapter` | passa | |
| `exists_by_sku_and_delete` | `database::reactive_product_persistence_adapter` | passa | |
| `search_filters_sorts_and_paginates` | `database::reactive_product_persistence_adapter` | passa | |
| `stream_emits_all_matching_products_in_order` | `database::reactive_product_persistence_adapter` | passa | |
| `search_on_empty_category_returns_nothing` | `database::reactive_product_persistence_adapter` | passa | |

### `adapter/out/persistence/jpa/reactive/ReactiveProductPersistenceAdapterUnitTest.java` (8)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `search_with_filters_uses_shared_hql_and_pages` | `lib::adapter::outbound::persistence::postgres::sqlx::product::tests` | passa | verifica SQL generato, parametri, `LIMIT`/`OFFSET` e mappatura della pagina |
| `search_without_filters_uses_find_all` | `lib::adapter::outbound::persistence::postgres::sqlx::product::tests` | passa | verifica SQL senza `WHERE` e pagina vuota |
| `find_by_id_maps_entity_or_returns_empty` | `database::reactive_product_persistence_adapter::unit` | passa | su PostgreSQL reale: verifica l'effetto, non le chiamate al repository Panache |
| `exists_by_sku_counts` | `database::reactive_product_persistence_adapter::unit` | passa | su PostgreSQL reale: verifica l'effetto, non le chiamate al repository Panache |
| `save_new_product_persists_and_flushes` | `database::reactive_product_persistence_adapter::unit` | passa | su PostgreSQL reale: verifica l'effetto, non le chiamate al repository Panache |
| `save_existing_product_updates_managed_entity_and_keeps_created_at` | `database::reactive_product_persistence_adapter::unit` | passa | su PostgreSQL reale: verifica l'effetto, non le chiamate al repository Panache |
| `save_missing_product_fails_with_not_found` | `database::reactive_product_persistence_adapter::unit` | passa | su PostgreSQL reale: verifica l'effetto, non le chiamate al repository Panache |
| `delete_delegates_to_repository` | `database::reactive_product_persistence_adapter::unit` | passa | niente `assertSame` sulla `Uni`: cancellare un prodotto esistente restituisce `true` |

### `application/service/reactive/ReactiveProductApplicationServiceTest.java` (18)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `nothing_happens_until_subscription` | `lib::application::service::reactive::product::tests` | passa | |
| `assigns_id_and_timestamps` | `lib::application::service::reactive::product::tests::create` | passa | |
| `publishes_only_after_commit` | `lib::application::service::reactive::product::tests::create` | passa | |
| `rejects_duplicate_sku_with_rollback_and_no_event` | `lib::application::service::reactive::product::tests::create` | passa | |
| `returns_existing_product` | `lib::application::service::reactive::product::tests::get_by_id` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::product::tests::delete` | passa | |
| `overwrites_all_fields_and_updates_timestamp` | `lib::application::service::reactive::product::tests::replace` | passa | |
| `keeping_own_sku_is_allowed` | `lib::application::service::reactive::product::tests::replace` | passa | |
| `rejects_sku_of_another_product` | `lib::application::service::reactive::product::tests::patch` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::product::tests::get_by_id` | passa | |
| `does_not_publish` | `lib::application::service::reactive::product::tests::replace` | passa | |
| `changes_only_provided_fields` | `lib::application::service::reactive::product::tests::patch` | passa | |
| `rejects_sku_of_another_product` | `lib::application::service::reactive::product::tests::replace` | passa | |
| `removes_product` | `lib::application::service::reactive::product::tests::delete` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::product::tests::replace` | passa | |
| `filters_by_name_category_price_and_active` | `lib::application::service::reactive::product::tests::search` | passa | |
| `paginates` | `lib::application::service::reactive::product::tests::search` | passa | |
| `stream_emits_all_matching_items_in_order_ignoring_pagination` | `lib::application::service::reactive::product::tests::search` | passa | |

### `e2e/ReactiveProductResourceE2ETest.java` (15)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `post_creates_product_and_returns_location` | `e2e::reactive_product_resource` | passa | |
| `post_with_invalid_body_returns_400` | `e2e::reactive_product_resource` | passa | |
| `post_with_duplicate_sku_returns_409` | `e2e::reactive_product_resource` | passa | |
| `get_by_id_returns_product` | `e2e::reactive_product_resource` | passa | |
| `get_by_id_missing_returns_404` | `e2e::reactive_product_resource` | passa | |
| `get_collection_applies_filters_sort_and_paging` | `e2e::reactive_product_resource` | passa | |
| `get_collection_with_invalid_paging_returns_400` | `e2e::reactive_product_resource` | passa | |
| `put_replaces_all_fields` | `e2e::reactive_product_resource` | passa | |
| `put_missing_returns_404` | `e2e::reactive_product_resource` | passa | |
| `patch_changes_only_provided_fields` | `e2e::reactive_product_resource` | passa | |
| `patch_with_invalid_value_returns_400` | `e2e::reactive_product_resource` | passa | |
| `delete_removes_product` | `e2e::reactive_product_resource` | passa | |
| `stream_returns_ndjson_with_all_matching_products_ignoring_pagination` | `e2e::reactive_product_resource` | passa | |
| `stream_with_invalid_params_returns_400` | `e2e::reactive_product_resource` | passa | |
| `same_table_as_the_blocking_stack` | `e2e::reactive_product_resource` | passa | |


## Change 004 (73 test)

### `adapter/in/rest/mapper/SupplierRestMapperTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `search_request_to_query_normalizes_filters_and_direction` | `lib::adapter::inbound::rest::supplier::mapper::tests` | passa | |
| `create_request_to_command_normalizes_text_and_categories` | `lib::adapter::inbound::rest::supplier::mapper::tests` | passa | |
| `create_and_replace_without_categories_mean_empty_list` | `lib::adapter::inbound::rest::supplier::mapper::tests` | passa | |
| `patch_request_keeps_nulls` | `lib::adapter::inbound::rest::supplier::mapper::tests` | passa | |
| `page_result_to_paged_response` | `lib::adapter::inbound::rest::supplier::mapper::tests` | passa | |

### `adapter/out/persistence/mongo/SupplierPersistenceAdapterTest.java` (14)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `save_insert_assigns_object_id_and_persists_all_fields` | `database::supplier_persistence_adapter` | passa | |
| `save_update_overwrites_fields_and_keeps_created_at` | `database::supplier_persistence_adapter` | passa | |
| `save_update_of_missing_supplier_throws` | `database::supplier_persistence_adapter` | passa | |
| `save_duplicate_code_violates_unique_index` | `database::supplier_persistence_adapter` | passa | |
| `find_missing_or_malformed_id_returns_empty` | `database::supplier_persistence_adapter` | passa | |
| `exists_by_code` | `database::supplier_persistence_adapter` | passa | |
| `delete_existing_and_missing` | `database::supplier_persistence_adapter` | passa | |
| `search_category_only_returns_all_tagged_suppliers` | `database::supplier_persistence_adapter` | passa | |
| `search_name_filter_is_case_insensitive_contains` | `database::supplier_persistence_adapter` | passa | |
| `search_name_filter_is_not_interpreted_as_regex` | `database::supplier_persistence_adapter` | passa | |
| `search_category_matches_element_of_array` | `database::supplier_persistence_adapter` | passa | |
| `search_combined_filters_sorted_desc` | `database::supplier_persistence_adapter` | passa | |
| `search_paginates_with_total_count` | `database::supplier_persistence_adapter` | passa | |
| `search_unknown_sort_field_falls_back_to_insertion_order` | `database::supplier_persistence_adapter` | passa | |

### `adapter/out/persistence/mongo/SupplierPersistenceAdapterUnitTest.java` (15)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `without_criteria_uses_empty_filter` | `lib::adapter::outbound::persistence::mongo::supplier::tests::search` | passa | |
| `all_criteria_build_bson_filter_with_quoted_regex` | `lib::adapter::outbound::persistence::mongo::supplier::tests::search` | passa | |
| `desc_direction_on_whitelisted_field` | `lib::adapter::outbound::persistence::mongo::supplier::tests::search` | passa | |
| `unknown_sort_field_falls_back_to_id` | `lib::adapter::outbound::persistence::mongo::supplier::tests::search` | passa | |
| `applies_page_and_maps_documents_with_total` | `lib::adapter::outbound::persistence::mongo::supplier::tests::search` | passa | |
| `insert_persists_new_document_and_returns_generated_id` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `update_rewrites_existing_document_and_keeps_created_at` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `update_of_missing_document_throws` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `update_with_malformed_id_throws_not_found_without_querying` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `duplicate_key_error_is_translated` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `other_write_errors_are_propagated` | `lib::adapter::outbound::persistence::mongo::supplier::tests::save` | passa | |
| `find_by_id_converts_string_to_object_id` | `lib::adapter::outbound::persistence::mongo::supplier::tests::lookup` | passa | |
| `find_by_malformed_id_returns_empty_without_querying` | `lib::adapter::outbound::persistence::mongo::supplier::tests::lookup` | passa | |
| `exists_by_code_counts_with_equality_filter` | `lib::adapter::outbound::persistence::mongo::supplier::tests::lookup` | passa | |
| `delete_by_id_delegates_and_tolerates_malformed_id` | `lib::adapter::outbound::persistence::mongo::supplier::tests::lookup` | passa | |

### `adapter/out/persistence/mongo/SupplierQueriesTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `empty_criteria_gives_empty_filter` | `lib::adapter::outbound::persistence::mongo::queries::tests` | passa | |
| `category_and_country_are_equality_filters` | `lib::adapter::outbound::persistence::mongo::queries::tests` | passa | |
| `sort_falls_back_to_id` | `lib::adapter::outbound::persistence::mongo::queries::tests` | passa | |
| `invalid_object_id_is_empty` | `lib::adapter::outbound::persistence::mongo::queries::tests` | passa | |
| `recognises_duplicate_key_errors` | `lib::adapter::outbound::persistence::mongo::queries::tests` | passa | |

### `adapter/out/persistence/mongo/mapper/SupplierDocumentMapperTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `copy_to_new_document_and_back_converts_object_id` | `lib::adapter::outbound::persistence::mongo::document::tests` | passa | |
| `copy_to_existing_document_preserves_id_and_created_at` | `lib::adapter::outbound::persistence::mongo::document::tests` | passa | |
| `null_object_id_maps_to_null` | `lib::adapter::outbound::persistence::mongo::document::tests` | passa | |

### `application/service/SupplierApplicationServiceTest.java` (17)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `assigns_id_and_timestamps` | `lib::application::service::supplier::tests::create` | passa | |
| `rejects_duplicate_code` | `lib::application::service::supplier::tests::create` | passa | |
| `returns_existing_supplier` | `lib::application::service::supplier::tests::get_by_id` | passa | |
| `throws_when_missing` | `lib::application::service::supplier::tests::delete` | passa | |
| `overwrites_all_fields_and_updates_timestamp` | `lib::application::service::supplier::tests::replace` | passa | |
| `keeping_own_code_is_allowed` | `lib::application::service::supplier::tests::replace` | passa | |
| `rejects_code_of_another_supplier` | `lib::application::service::supplier::tests::patch` | passa | |
| `throws_when_missing` | `lib::application::service::supplier::tests::get_by_id` | passa | |
| `changes_only_provided_fields` | `lib::application::service::supplier::tests::patch` | passa | |
| `categories_replace_the_whole_list` | `lib::application::service::supplier::tests::patch` | passa | |
| `rejects_code_of_another_supplier` | `lib::application::service::supplier::tests::replace` | passa | |
| `removes_supplier` | `lib::application::service::supplier::tests::delete` | passa | |
| `throws_when_missing` | `lib::application::service::supplier::tests::replace` | passa | |
| `filters_by_name_country_category_and_active` | `lib::application::service::supplier::tests::search` | passa | |
| `category_matches_any_element_of_the_list` | `lib::application::service::supplier::tests::search` | passa | |
| `paginates` | `lib::application::service::supplier::tests::search` | passa | |
| `empty_result` | `lib::application::service::supplier::tests::search` | passa | |

### `e2e/SupplierResourceE2ETest.java` (14)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `post_creates_supplier_and_returns_location` | `e2e::supplier_resource` | passa | |
| `post_with_invalid_body_returns_400` | `e2e::supplier_resource` | passa | |
| `post_with_duplicate_code_returns_409` | `e2e::supplier_resource` | passa | |
| `get_by_id_returns_supplier` | `e2e::supplier_resource` | passa | |
| `get_by_id_missing_returns_404` | `e2e::supplier_resource` | passa | |
| `get_by_malformed_id_returns_404` | `e2e::supplier_resource` | passa | |
| `get_collection_applies_filters_sort_and_paging` | `e2e::supplier_resource` | passa | |
| `get_collection_with_invalid_params_returns_400` | `e2e::supplier_resource` | passa | |
| `put_replaces_all_fields` | `e2e::supplier_resource` | passa | |
| `put_missing_returns_404` | `e2e::supplier_resource` | passa | |
| `patch_changes_only_provided_fields` | `e2e::supplier_resource` | passa | |
| `patch_categories_replaces_the_list` | `e2e::supplier_resource` | passa | |
| `patch_with_invalid_value_returns_400` | `e2e::supplier_resource` | passa | |
| `delete_removes_supplier` | `e2e::supplier_resource` | passa | |


## Change 005 (46 test)

### `adapter/out/persistence/mongo/reactive/ReactiveSupplierPersistenceAdapterTest.java` (6)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `save_insert_and_find_by_id` | `database::reactive_supplier_persistence_adapter` | passa | |
| `save_update_rewrites_document` | `database::reactive_supplier_persistence_adapter` | passa | |
| `duplicate_code_is_translated_by_the_unique_index` | `database::reactive_supplier_persistence_adapter` | passa | |
| `exists_and_delete` | `database::reactive_supplier_persistence_adapter` | passa | |
| `search_and_stream_on_the_same_filters` | `database::reactive_supplier_persistence_adapter` | passa | |
| `invalid_id_is_not_found` | `database::reactive_supplier_persistence_adapter` | passa | |

### `adapter/out/persistence/mongo/reactive/ReactiveSupplierPersistenceAdapterUnitTest.java` (9)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `search_combines_list_and_count` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `stream_maps_documents_from_the_cursor` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `invalid_id_returns_empty_without_querying` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `find_by_id_maps_document` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `save_new_supplier_persists` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | mock di `SupplierStore`: `persist` diventa `insert_one` |
| `save_existing_supplier_reads_copies_and_updates` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | mock di `SupplierStore`: verifica il documento passato a `replace_one` |
| `save_missing_supplier_fails_with_not_found` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `duplicate_key_failure_is_translated` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | |
| `other_write_failures_are_propagated` | `lib::adapter::outbound::persistence::mongo::reactive_supplier::tests` | passa | `DomainError::Infrastructure` con l'errore del driver come sorgente |

### `application/service/reactive/ReactiveSupplierApplicationServiceTest.java` (15)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `assigns_id_and_timestamps` | `lib::application::service::reactive::supplier::tests::create` | passa | |
| `rejects_duplicate_code` | `lib::application::service::reactive::supplier::tests::create` | passa | |
| `returns_existing_supplier` | `lib::application::service::reactive::supplier::tests::get_by_id` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::supplier::tests::delete` | passa | |
| `overwrites_all_fields_and_updates_timestamp` | `lib::application::service::reactive::supplier::tests::replace` | passa | |
| `keeping_own_code_is_allowed` | `lib::application::service::reactive::supplier::tests::replace` | passa | |
| `rejects_code_of_another_supplier` | `lib::application::service::reactive::supplier::tests::patch` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::supplier::tests::get_by_id` | passa | |
| `changes_only_provided_fields` | `lib::application::service::reactive::supplier::tests::patch` | passa | |
| `rejects_code_of_another_supplier` | `lib::application::service::reactive::supplier::tests::replace` | passa | |
| `removes_supplier` | `lib::application::service::reactive::supplier::tests::delete` | passa | |
| `fails_when_missing` | `lib::application::service::reactive::supplier::tests::replace` | passa | |
| `filters_by_name_country_category_and_active` | `lib::application::service::reactive::supplier::tests::search` | passa | |
| `paginates` | `lib::application::service::reactive::supplier::tests::search` | passa | |
| `stream_emits_all_matching_items_in_order` | `lib::application::service::reactive::supplier::tests::search` | passa | |

### `e2e/ReactiveSupplierResourceE2ETest.java` (16)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `post_creates_supplier_and_returns_location` | `e2e::reactive_supplier_resource` | passa | |
| `post_with_invalid_body_returns_400` | `e2e::reactive_supplier_resource` | passa | |
| `post_with_duplicate_code_returns_409` | `e2e::reactive_supplier_resource` | passa | |
| `get_by_id_returns_supplier` | `e2e::reactive_supplier_resource` | passa | |
| `get_by_id_missing_returns_404` | `e2e::reactive_supplier_resource` | passa | |
| `get_by_malformed_id_returns_404` | `e2e::reactive_supplier_resource` | passa | |
| `get_collection_applies_filters_sort_and_paging` | `e2e::reactive_supplier_resource` | passa | |
| `get_collection_with_invalid_params_returns_400` | `e2e::reactive_supplier_resource` | passa | |
| `put_replaces_all_fields` | `e2e::reactive_supplier_resource` | passa | |
| `put_missing_returns_404` | `e2e::reactive_supplier_resource` | passa | |
| `patch_changes_only_provided_fields` | `e2e::reactive_supplier_resource` | passa | |
| `patch_categories_replaces_the_list` | `e2e::reactive_supplier_resource` | passa | |
| `patch_with_invalid_value_returns_400` | `e2e::reactive_supplier_resource` | passa | |
| `delete_removes_supplier` | `e2e::reactive_supplier_resource` | passa | |
| `stream_returns_ndjson_from_the_mongodb_cursor` | `e2e::reactive_supplier_resource` | passa | |
| `same_collection_as_the_blocking_stack` | `e2e::reactive_supplier_resource` | passa | |


## Change 006 (42 test)

### `adapter/in/rest/mapper/CategoryInsightsRestMapperTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `request_to_query_trims_category` | `lib::adapter::inbound::rest::insights::mapper::tests` | passa | |
| `result_to_response_copies_all_sections` | `lib::adapter::inbound::rest::insights::mapper::tests` | passa | |
| `empty_category_keeps_null_prices` | `lib::adapter::inbound::rest::insights::mapper::tests` | passa | |

### `adapter/out/persistence/jpa/CategoryStatisticsPersistenceAdapterTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `computes_aggregates_of_the_category` | `database::category_statistics_persistence_adapter::blocking` | passa | |
| `category_match_is_case_insensitive` | `database::category_statistics_persistence_adapter::blocking` | passa | |
| `empty_category_returns_empty_statistics` | `database::category_statistics_persistence_adapter::blocking` | passa | |

### `adapter/out/persistence/jpa/CategoryStatisticsPersistenceAdapterUnitTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `queries_with_lowercase_category_and_converts_aggregates` | `lib::adapter::outbound::persistence::postgres::diesel::statistics::tests` | passa | |
| `accepts_integer_sums` | `lib::adapter::outbound::persistence::postgres::diesel::statistics::tests` | passa | |
| `empty_category_returns_empty_statistics` | `lib::adapter::outbound::persistence::postgres::diesel::statistics::tests` | passa | |

### `adapter/out/persistence/jpa/reactive/ReactiveCategoryStatisticsPersistenceAdapterTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `computes_aggregates_of_the_category` | `database::category_statistics_persistence_adapter::reactive` | passa | |
| `category_match_is_case_insensitive` | `database::category_statistics_persistence_adapter::reactive` | passa | |
| `empty_category_returns_empty_statistics` | `database::category_statistics_persistence_adapter::reactive` | passa | |

### `application/service/CategoryInsightsApplicationServiceTest.java` (7)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `aggregates_statistics_and_simulation` | `lib::application::service::insights::tests` | passa | |
| `passes_query_parameters_to_both_operations` | `lib::application::service::insights::tests` | passa | |
| `runs_the_two_operations_in_parallel_on_their_own_executors` | `lib::application::service::insights::tests` | passa | |
| `total_time_is_close_to_the_slowest_task_not_to_the_sum` | `lib::application::service::insights::tests` | passa | |
| `reader_failure_is_propagated_unchanged` | `lib::application::service::insights::tests` | passa | |
| `simulator_failure_is_propagated_unchanged` | `lib::application::service::insights::tests` | passa | |
| `slow_operation_raises_timeout` | `lib::application::service::insights::tests` | passa | |

### `application/service/reactive/ReactiveCategoryInsightsApplicationServiceTest.java` (8)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `aggregates_statistics_and_simulation` | `lib::application::service::reactive::insights::tests` | passa | |
| `is_lazy_until_subscription` | `lib::application::service::reactive::insights::tests` | passa | |
| `simulation_runs_on_the_cpu_executor` | `lib::application::service::reactive::insights::tests` | passa | |
| `both_branches_run_in_parallel` | `lib::application::service::reactive::insights::tests` | passa | |
| `total_time_is_close_to_the_slowest_branch_not_to_the_sum` | `lib::application::service::reactive::insights::tests` | passa | |
| `reader_failure_is_propagated_unchanged` | `lib::application::service::reactive::insights::tests` | passa | |
| `simulator_failure_is_propagated_unchanged` | `lib::application::service::reactive::insights::tests` | passa | |
| `slow_branch_raises_timeout` | `lib::application::service::reactive::insights::tests` | passa | |

### `application/simulation/MonteCarloDemandSimulatorTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `same_input_gives_same_result` | `lib::application::simulation::monte_carlo::tests` | passa | |
| `category_is_case_insensitive` | `lib::application::simulation::monte_carlo::tests` | passa | |
| `different_categories_give_different_results` | `lib::application::simulation::monte_carlo::tests` | passa | |
| `results_are_in_the_expected_range` | `lib::application::simulation::monte_carlo::tests` | passa | |
| `rejects_non_positive_iterations` | `lib::application::simulation::monte_carlo::tests` | passa | |

### `e2e/CategoryInsightsResourceE2ETest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `returns_statistics_and_simulation_for_the_category` | `e2e::category_insights_resource::blocking` | passa | |
| `category_is_case_insensitive_and_trimmed` | `e2e::category_insights_resource::blocking` | passa | |
| `empty_category_returns_zero_counts_and_null_prices` | `e2e::category_insights_resource::blocking` | passa | |
| `uses_default_simulations_when_not_given` | `e2e::category_insights_resource::blocking` | passa | |
| `rejects_simulations_out_of_range` | `e2e::category_insights_resource::blocking` | passa | |

### `e2e/ReactiveCategoryInsightsResourceE2ETest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `returns_statistics_and_simulation_for_the_category` | `e2e::category_insights_resource::reactive` | passa | |
| `category_is_case_insensitive_and_trimmed` | `e2e::category_insights_resource::reactive` | passa | |
| `empty_category_returns_zero_counts_and_null_prices` | `e2e::category_insights_resource::reactive` | passa | |
| `uses_default_simulations_when_not_given` | `e2e::category_insights_resource::reactive` | passa | |
| `rejects_simulations_out_of_range` | `e2e::category_insights_resource::reactive` | passa | |


## Change 007 (36 test)

### `adapter/in/messaging/kafka/ProductImportedConsumerUnitTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `valid_message_is_mapped_and_handled` | `lib::adapter::inbound::messaging::kafka::product_imported::tests` | passa | eccezioni come varianti di `ConsumeError`; `verifyNoInteractions` è un mock senza attese |
| `invalid_message_is_rejected_without_calling_use_case` | `lib::adapter::inbound::messaging::kafka::product_imported::tests` | passa | eccezioni come varianti di `ConsumeError`; `verifyNoInteractions` è un mock senza attese |
| `missing_data_is_rejected` | `lib::adapter::inbound::messaging::kafka::product_imported::tests` | passa | eccezioni come varianti di `ConsumeError`; `verifyNoInteractions` è un mock senza attese |
| `null_payload_from_failed_deserialization_is_rejected` | `lib::adapter::inbound::messaging::kafka::product_imported::tests` | passa | eccezioni come varianti di `ConsumeError`; `verifyNoInteractions` è un mock senza attese |
| `unknown_event_type_is_ignored` | `lib::adapter::inbound::messaging::kafka::product_imported::tests` | passa | eccezioni come varianti di `ConsumeError`; `verifyNoInteractions` è un mock senza attese |

### `adapter/in/messaging/kafka/mapper/ProductMessageMapperTest.java` (1)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `maps_message_to_command_and_trims_text_fields` | `lib::adapter::inbound::messaging::kafka::mapper::tests` | passa | |

### `adapter/in/messaging/kafka/reactive/ReactiveProductImportedConsumerUnitTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `valid_message_is_mapped_and_handled` | `lib::adapter::inbound::messaging::kafka::reactive::tests` | passa | `Uni` fallito diventa `Err(ConsumeError)` |
| `use_case_failure_fails_the_uni` | `lib::adapter::inbound::messaging::kafka::reactive::tests` | passa | `Uni` fallito diventa `Err(ConsumeError)` |
| `invalid_message_fails_without_calling_use_case` | `lib::adapter::inbound::messaging::kafka::reactive::tests` | passa | `Uni` fallito diventa `Err(ConsumeError)` |
| `null_payload_fails` | `lib::adapter::inbound::messaging::kafka::reactive::tests` | passa | `Uni` fallito diventa `Err(ConsumeError)` |
| `unknown_event_type_completes_without_handling` | `lib::adapter::inbound::messaging::kafka::reactive::tests` | passa | `Uni` fallito diventa `Err(ConsumeError)` |

### `adapter/out/messaging/kafka/KafkaProductEventPublisherUnitTest.java` (4)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `sends_only_after_commit_when_transaction_is_active` | `lib::adapter::outbound::messaging::kafka::product::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |
| `does_not_send_on_rollback` | `lib::adapter::outbound::messaging::kafka::product::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |
| `sends_immediately_without_transaction` | `lib::adapter::outbound::messaging::kafka::product::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |
| `uses_sku_as_record_key` | `lib::adapter::outbound::messaging::kafka::product::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |

### `adapter/out/messaging/kafka/mapper/ProductCreatedMessageMapperTest.java` (1)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `maps_product_to_message_with_given_event_id_and_instant` | `lib::adapter::outbound::messaging::kafka::message::tests` | passa | |

### `adapter/out/messaging/kafka/reactive/ReactiveKafkaProductEventPublisherUnitTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `sends_message_keyed_by_sku_and_completes_on_ack` | `lib::adapter::outbound::messaging::kafka::reactive_product::tests` | passa | |
| `is_lazy_until_subscription` | `lib::adapter::outbound::messaging::kafka::reactive_product::tests` | passa | |
| `broker_failure_is_logged_and_recovered` | `lib::adapter::outbound::messaging::kafka::reactive_product::tests` | passa | |

### `application/handler/ProductImportedHandlerTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `saves_product_mapped_from_command` | `lib::application::handler::product_imported::tests` | passa | |
| `publishes_created_event_for_persisted_product` | `lib::application::handler::product_imported::tests` | passa | |
| `existing_sku_is_ignored_without_saving_or_publishing` | `lib::application::handler::product_imported::tests` | passa | |

### `application/handler/reactive/ReactiveProductImportedHandlerTest.java` (2)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `saves_product_and_publishes_after_commit` | `lib::application::handler::reactive::tests` | passa | |
| `existing_sku_is_ignored_without_saving_or_publishing` | `lib::application::handler::reactive::tests` | passa | |

### `e2e/ProductKafkaE2ETest.java` (6)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `imported_event_creates_product_and_emits_product_created` | `e2e::product_kafka` | passa | |
| `same_sku_imported_twice_creates_a_single_product` | `e2e::product_kafka` | passa | |
| `rest_creation_emits_product_created_keyed_by_sku` | `e2e::product_kafka` | passa | |
| `duplicate_rest_creation_does_not_emit_a_second_event` | `e2e::product_kafka` | passa | |
| `invalid_event_goes_to_dead_letter_queue` | `e2e::product_kafka` | passa | |
| `malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer` | `e2e::product_kafka` | passa | |

### `e2e/ReactiveProductKafkaE2ETest.java` (6)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `imported_event_creates_product_and_emits_product_created` | `e2e::reactive_product_kafka` | passa | |
| `same_sku_imported_twice_creates_a_single_product` | `e2e::reactive_product_kafka` | passa | |
| `rest_creation_emits_product_created_keyed_by_sku` | `e2e::reactive_product_kafka` | passa | |
| `duplicate_rest_creation_does_not_emit_a_second_event` | `e2e::reactive_product_kafka` | passa | |
| `invalid_event_goes_to_dead_letter_queue` | `e2e::reactive_product_kafka` | passa | |
| `malformed_json_goes_to_dead_letter_queue_without_stopping_the_consumer` | `e2e::reactive_product_kafka` | passa | |


## Change 008 (40 test)

### `adapter/in/rest/reservation/ReservationRestMapperTest.java` (2)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `blank_note_and_filters_become_null` | `lib::adapter::inbound::rest::reservation::mapper::tests` | passa | |
| `stock_item_response_includes_the_available_quantity` | `lib::adapter::inbound::rest::reservation::mapper::tests` | passa | |

### `adapter/out/bus/cdi/CdiCommandBusTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `command_and_chained_events_share_one_transaction_on_other_threads` | `database::command_bus` | passa | |
| `failure_in_command_handler_rolls_back_and_surfaces_the_original_exception` | `database::command_bus` | passa | |
| `failure_in_a_later_event_handler_rolls_back_everything` | `database::command_bus` | passa | |
| `each_command_has_its_own_transaction` | `database::command_bus` | passa | |
| `command_without_handler_fails` | `database::command_bus` | passa | |

### `adapter/out/messaging/kafka/reservation/KafkaReservationIntegrationEventPublisherUnitTest.java` (3)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `sends_only_after_commit_keyed_by_reservation_id` | `lib::adapter::outbound::messaging::kafka::reservation::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |
| `does_not_send_on_rollback` | `lib::adapter::outbound::messaging::kafka::reservation::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |
| `requires_a_transaction` | `lib::adapter::outbound::messaging::kafka::reservation::tests` | passa | `Emitter` è un mock del trait; il registro JTA è un registro di callback, `None` vale nessuna transazione |

### `application/reservation/ReservationHandlersTest.java` (6)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `command_changes_only_the_first_aggregate_and_the_event_the_second` | `lib::application::reservation::handler::tests` | passa | |
| `change_and_cancel_realign_the_stock` | `lib::application::reservation::handler::tests` | passa | |
| `patch_keeps_the_missing_fields` | `lib::application::reservation::handler::tests` | passa | |
| `insufficient_stock_publishes_nothing` | `lib::application::reservation::handler::tests` | passa | |
| `missing_or_duplicate_aggregates_are_rejected_without_a_reply` | `lib::application::reservation::handler::tests` | passa | |
| `adjust_changes_the_physical_stock` | `lib::application::reservation::handler::tests` | passa | |

### `domain/reservation/StockItemTest.java` (5)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `allocate_and_release_move_the_available_quantity` | `lib::domain::reservation::stock_item::tests` | passa | |
| `cannot_allocate_more_than_available` | `lib::domain::reservation::stock_item::tests` | passa | |
| `cannot_release_more_than_allocated` | `lib::domain::reservation::stock_item::tests` | passa | |
| `on_hand_cannot_go_below_allocated` | `lib::domain::reservation::stock_item::tests` | passa | |
| `rejects_non_positive_quantities` | `lib::domain::reservation::stock_item::tests` | passa | |

### `domain/reservation/StockReservationTest.java` (8)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `place_registers_the_event_once` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `customer_share_counts_the_other_reservations_of_the_same_customer` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `unknown_sku_is_rejected` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `increase_is_checked_without_counting_itself_twice` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `reduction_is_allowed_even_over_the_limit` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `changing_only_the_note_raises_no_event` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `cancel_registers_the_quantity_to_release` | `lib::domain::reservation::stock_reservation::tests` | passa | |
| `share_must_be_between_zero_and_one` | `lib::domain::reservation::stock_reservation::tests` | passa | |

### `e2e/ReservationKafkaE2ETest.java` (1)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `emits_one_event_per_committed_operation_and_none_on_rollback` | `e2e::reservation_kafka` | passa | |

### `e2e/ReservationResourceE2ETest.java` (10)

| Test | Test Rust | Stato | Adattamento |
|---|---|---|---|
| `post_saves_both_aggregates` | `e2e::reservation_resource` | passa | |
| `put_and_patch_realign_the_stock` | `e2e::reservation_resource` | passa | |
| `delete_releases_the_stock` | `e2e::reservation_resource` | passa | |
| `search_filters_sorts_and_pages` | `e2e::reservation_resource` | passa | |
| `invalid_requests_return_400` | `e2e::reservation_resource` | passa | |
| `unknown_sku_returns_404` | `e2e::reservation_resource` | passa | |
| `customer_share_spans_all_the_reservations_of_the_customer` | `e2e::reservation_resource` | passa | |
| `failure_on_the_second_aggregate_rolls_back_the_first` | `e2e::reservation_resource` | passa | |
| `stock_item_rules` | `e2e::reservation_resource` | passa | |
| `concurrent_requests_never_break_the_customer_share` | `e2e::reservation_resource` | passa | |


## Change 009, frontend (25 test)

### `App.test.tsx` (3)

| Test | Stato | Adattamento |
|---|---|---|
| mostra nel menù laterale le funzionalità di ogni sezione | passa | |
| naviga alla sezione scelta e aggiorna il breadcrumb | passa | |
| reindirizza un path sconosciuto alla panoramica | passa | |

### `features/products/products-page.test.tsx` (4)

| Test | Stato | Adattamento |
|---|---|---|
| carica la prima pagina dal path della modalità e mostra le righe | passa | |
| applica il filtro per nome e l’ordinamento lato server | passa | |
| crea un prodotto e mostra sul campo il conflitto di SKU restituito dal backend | passa | |
| mostra gli errori di validazione del form senza chiamare il backend | passa | |

### `features/reservations/reservations-page.test.tsx` (4)

| Test | Stato | Adattamento |
|---|---|---|
| dopo la creazione ricarica anche le giacenze | passa | |
| mostra nel form la regola di dominio violata (422) | passa | |
| in modifica invia solo quantità e nota | passa | |
| elimina dopo conferma e libera la giacenza | passa | |

### `features/schemas.test.ts` (4)

| Test | Stato | Adattamento |
|---|---|---|
| accetta la virgola decimale e converte nei tipi del backend | passa | |
| normalizza categorie e paese | passa | |
| rifiuta email non valide e paesi non ISO | passa | |
| parseCategories scarta vuoti e duplicati | passa | |

### `lib/api/http.test.ts` (7)

| Test | Stato | Adattamento |
|---|---|---|
| omette valori vuoti e serializza booleani e numeri | passa | |
| restituisce stringa vuota senza parametri | passa | |
| mappa il ViolationReport di Quarkus sui nomi dei campi | passa | |
| usa code e message di ErrorResponse | passa | |
| gestisce un corpo non JSON | passa | |
| invia JSON e restituisce undefined su 204 | passa | |
| trasforma un errore di rete in ApiError NETWORK_ERROR | passa | |

### `lib/api/ndjson.test.ts` (3)

| Test | Stato | Adattamento |
|---|---|---|
| ricompone righe spezzate tra chunk diversi | passa | |
| non emette nulla per un corpo vuoto | passa | |
| gestisce caratteri multibyte divisi tra chunk | passa | |

## Test aggiuntivi

Coprono codice che nell'originale era del framework. Non sostituiscono nessun test Java.

| Test Rust | Cosa copre |
|---|---|
| `database::command_bus::panic_in_a_handler_becomes_an_error` | bus |
| `database::command_bus::second_handler_for_the_same_command_is_rejected_at_startup` | bus |
| `database::reservation_unit_of_work::an_aggregate_can_be_saved_twice_in_the_same_transaction` | unit of work e lock ottimistico |
| `database::reservation_unit_of_work::concurrent_registration_of_the_same_sku_is_a_duplicate` | unit of work e lock ottimistico |
| `database::reservation_unit_of_work::dropping_without_commit_rolls_back` | unit of work e lock ottimistico |
| `database::reservation_unit_of_work::search_treats_like_wildcards_as_plain_text` | unit of work e lock ottimistico |
| `database::reservation_unit_of_work::stale_version_is_rejected_even_after_a_second_read` | unit of work e lock ottimistico |
| `e2e::product_kafka::shutdown_waits_for_consumers_and_delivers_pending_events` | arresto e broker assente |
| `e2e::product_kafka::unreachable_broker_fails_neither_the_request_nor_the_shutdown` | arresto e broker assente |
| `e2e::request_body::malformed_body_returns_400` | lettura del corpo (RESTEasy) |
| `e2e::request_body::missing_or_null_body_is_a_constraint_violation` | lettura del corpo (RESTEasy) |
| `lib::adapter::decimal::tests::keeps_digits_and_scale` | numeri JSON (Jackson) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::dlq_failure_is_retried_before_moving_on` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::failed_message_reaches_the_dlq_unchanged` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::handler_panic_does_not_stop_the_consumer` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::shutdown_completes_the_current_message_and_restart_resumes_from_the_next` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::topic_created_after_startup_is_found_within_seconds` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::channel::tests::unavailable_dlq_neither_blocks_shutdown_nor_loses_the_message` | offset, DLQ e arresto (SmallRye) |
| `lib::adapter::inbound::messaging::kafka::product_imported::tests::unreadable_payloads_are_rejected` | deserializzazione (SmallRye) |
| `lib::adapter::inbound::rest::ndjson::tests::a_later_error_interrupts_the_body` | stream NDJSON (RESTEasy) |
| `lib::adapter::inbound::rest::ndjson::tests::an_error_before_the_first_item_is_a_regular_error` | stream NDJSON (RESTEasy) |
| `lib::adapter::inbound::rest::ndjson::tests::writes_one_object_per_line` | stream NDJSON (RESTEasy) |
| `lib::adapter::outbound::messaging::kafka::message::tests::json_format_is_the_public_contract` | formato pubblico JSON (Jackson) |
| `lib::adapter::outbound::messaging::kafka::producer::tests::readiness_follows_the_broker` | producer e readiness (SmallRye) |
| `lib::adapter::outbound::messaging::kafka::producer::tests::refused_record_reports_the_failure_once` | producer e readiness (SmallRye) |
| `lib::adapter::validation::tests::digits_bounds` | vincoli (Hibernate Validator) |
| `lib::adapter::validation::tests::email_format` | vincoli (Hibernate Validator) |
| `lib::adapter::validation::tests::missing_values_violate_only_presence_constraints` | vincoli (Hibernate Validator) |
| `lib::adapter::validation::tests::violations_carry_the_full_path` | vincoli (Hibernate Validator) |
| `lib::application::simulation::monte_carlo::tests::matches_the_java_implementation` | valori di riferimento presi dal codice Java |
| `lib::config::settings::tests::credentials_are_encoded_into_the_url` | configurazione |
