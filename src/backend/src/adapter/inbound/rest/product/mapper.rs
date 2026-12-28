//! Mappatura request -> command/query e result -> response (`ProductRestMapper`).

use crate::adapter::inbound::rest::product::request::{
    CreateProductRequest, PatchProductRequest, ReplaceProductRequest, SearchProductsRequest,
};
use crate::adapter::inbound::rest::product::response::ProductResponse;
use crate::adapter::inbound::rest::response::PagedResponse;
use crate::adapter::text::{blank_to_none, required, trim};
use crate::application::command::product::{
    CreateProductCommand, DeleteProductCommand, PatchProductCommand, ReplaceProductCommand,
};
use crate::application::dto::product::ProductResult;
use crate::application::pagination::{PageResult, SortDirection};
use crate::application::query::product::{GetProductByIdQuery, SearchProductsQuery};
use crate::domain::exception::DomainError;

pub fn to_search_query(request: SearchProductsRequest) -> Result<SearchProductsQuery, DomainError> {
    Ok(SearchProductsQuery {
        name: blank_to_none(request.name.as_deref()),
        category: blank_to_none(request.category.as_deref()),
        min_price: request.min_price,
        max_price: request.max_price,
        active: request.active,
        page: request.page,
        size: request.size,
        direction: SortDirection::from_string(Some(&request.direction))?,
        sort_by: Some(request.sort),
    })
}

pub fn to_get_query(id: i64) -> GetProductByIdQuery {
    GetProductByIdQuery { id }
}

/// La request deve essere gia' validata: un campo obbligatorio assente e' comunque rifiutato.
pub fn to_create_command(
    request: CreateProductRequest,
) -> Result<CreateProductCommand, DomainError> {
    Ok(CreateProductCommand {
        sku: trim(&required(request.sku, "sku")?),
        name: trim(&required(request.name, "name")?),
        description: request.description,
        category: trim(&required(request.category, "category")?),
        price: required(request.price, "price")?,
        stock: required(request.stock, "stock")?,
        active: required(request.active, "active")?,
    })
}

/// Come `to_create_command`, per la sostituzione.
pub fn to_replace_command(
    id: i64,
    request: ReplaceProductRequest,
) -> Result<ReplaceProductCommand, DomainError> {
    Ok(ReplaceProductCommand {
        id,
        sku: trim(&required(request.sku, "sku")?),
        name: trim(&required(request.name, "name")?),
        description: request.description,
        category: trim(&required(request.category, "category")?),
        price: required(request.price, "price")?,
        stock: required(request.stock, "stock")?,
        active: required(request.active, "active")?,
    })
}

pub fn to_patch_command(id: i64, request: PatchProductRequest) -> PatchProductCommand {
    PatchProductCommand {
        id,
        sku: request.sku.as_deref().map(trim),
        name: request.name.as_deref().map(trim),
        description: request.description,
        category: request.category.as_deref().map(trim),
        price: request.price,
        stock: request.stock,
        active: request.active,
    }
}

pub fn to_delete_command(id: i64) -> DeleteProductCommand {
    DeleteProductCommand { id }
}

pub fn to_response(result: ProductResult) -> ProductResponse {
    ProductResponse {
        id: result.id,
        sku: result.sku,
        name: result.name,
        description: result.description,
        category: result.category,
        price: result.price,
        stock: result.stock,
        active: result.active,
        created_at: result.created_at,
        updated_at: result.updated_at,
    }
}

pub fn to_paged_response(page: PageResult<ProductResult>) -> PagedResponse<ProductResponse> {
    PagedResponse::from_page(page, to_response)
}

#[cfg(test)]
mod tests {
    use bigdecimal::BigDecimal;
    use chrono::{DateTime, Utc};

    use super::*;

    #[test]
    fn search_request_to_query_normalizes_blank_filters_and_direction() {
        let request = SearchProductsRequest {
            name: Some("  ".into()),
            category: Some(" peripherals ".into()),
            page: 2,
            size: 10,
            sort: "price".into(),
            direction: "DESC".into(),
            ..Default::default()
        };

        let query = to_search_query(request).unwrap();

        assert_eq!(query.name, None);
        assert_eq!(query.category.as_deref(), Some("peripherals"));
        assert_eq!(query.page, 2);
        assert_eq!(query.size, 10);
        assert_eq!(query.sort_by.as_deref(), Some("price"));
        assert_eq!(query.direction, SortDirection::Desc);
    }

    #[test]
    fn create_request_to_command_trims_text() {
        let request = CreateProductRequest {
            sku: Some(" SKU-1 ".into()),
            name: Some(" Mouse ".into()),
            description: Some("d".into()),
            category: Some(" peripherals ".into()),
            price: Some("9.99".parse().unwrap()),
            stock: Some(4),
            active: Some(true),
        };

        let command = to_create_command(request).unwrap();

        assert_eq!(command.sku, "SKU-1");
        assert_eq!(command.name, "Mouse");
        assert_eq!(command.category, "peripherals");
        assert_eq!(command.stock, 4);
    }

    #[test]
    fn patch_request_keeps_nulls() {
        let request = PatchProductRequest {
            name: Some(" Nuovo ".into()),
            ..Default::default()
        };

        let command = to_patch_command(5, request);

        assert_eq!(command.id, 5);
        assert_eq!(command.name.as_deref(), Some("Nuovo"));
        assert_eq!(command.sku, None);
        assert_eq!(command.price, None);
        assert_eq!(command.active, None);
    }

    #[test]
    fn page_result_to_paged_response() {
        let now: DateTime<Utc> = "2026-01-01T00:00:00Z".parse().unwrap();
        let result = ProductResult {
            id: 1,
            sku: "S".into(),
            name: "N".into(),
            description: None,
            category: "c".into(),
            price: BigDecimal::from(10),
            stock: 1,
            active: true,
            created_at: now,
            updated_at: now,
        };
        let page = PageResult::new(vec![result], 21, 0, 10);

        let response = to_paged_response(page);

        assert_eq!(response.items.len(), 1);
        assert_eq!(response.total_elements, 21);
        assert_eq!(response.total_pages, 3);
        assert_eq!(response.items[0].sku, "S");
    }
}
