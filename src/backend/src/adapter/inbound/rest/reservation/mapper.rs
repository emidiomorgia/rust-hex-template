//! Contratto HTTP <-> command, query e view (`ReservationRestMapper`).

use uuid::Uuid;

use super::request::{
    AdjustStockRequest, ChangeReservationRequest, PatchReservationRequest, PlaceReservationRequest,
    RegisterStockItemRequest, SearchReservationsRequest, SearchStockItemsRequest,
};
use super::response::{ReservationResponse, StockItemResponse};
use crate::adapter::inbound::rest::response::PagedResponse;
use crate::adapter::text::{blank_to_none, required, trim};
use crate::application::pagination::{PageRequest, PageResult, SortDirection};
use crate::application::reservation::command::{
    AdjustStockCommand, ChangeReservationCommand, PatchReservationCommand, PlaceReservationCommand,
    RegisterStockItemCommand,
};
use crate::application::reservation::query::{SearchReservationsQuery, SearchStockItemsQuery};
use crate::application::reservation::view::{ReservationView, StockItemView};
use crate::domain::exception::DomainError;

pub fn to_place_command(
    request: PlaceReservationRequest,
) -> Result<PlaceReservationCommand, DomainError> {
    Ok(PlaceReservationCommand {
        sku: required(request.sku, "sku")?,
        customer_code: required(request.customer_code, "customerCode")?,
        quantity: required(request.quantity, "quantity")?,
        note: blank_to_none(request.note.as_deref()),
    })
}

pub fn to_change_command(
    id: Uuid,
    request: ChangeReservationRequest,
) -> Result<ChangeReservationCommand, DomainError> {
    Ok(ChangeReservationCommand {
        id,
        quantity: required(request.quantity, "quantity")?,
        note: blank_to_none(request.note.as_deref()),
    })
}

pub fn to_patch_command(id: Uuid, request: PatchReservationRequest) -> PatchReservationCommand {
    PatchReservationCommand {
        id,
        quantity: request.quantity,
        note: blank_to_none(request.note.as_deref()),
    }
}

pub fn to_register_command(
    request: RegisterStockItemRequest,
) -> Result<RegisterStockItemCommand, DomainError> {
    Ok(RegisterStockItemCommand {
        sku: required(request.sku, "sku")?,
        product_name: trim(&required(request.product_name, "productName")?),
        on_hand: required(request.on_hand, "onHand")?,
    })
}

pub fn to_adjust_command(
    sku: String,
    request: AdjustStockRequest,
) -> Result<AdjustStockCommand, DomainError> {
    Ok(AdjustStockCommand {
        sku,
        on_hand: required(request.on_hand, "onHand")?,
    })
}

pub fn to_reservations_query(
    request: SearchReservationsRequest,
) -> Result<SearchReservationsQuery, DomainError> {
    let direction = SortDirection::from_string(Some(&request.direction))?;
    Ok(SearchReservationsQuery {
        sku: blank_to_none(request.sku.as_deref()),
        customer_code: blank_to_none(request.customer_code.as_deref()),
        page: PageRequest::new(request.page, request.size, Some(request.sort), direction)?,
    })
}

pub fn to_stock_items_query(
    request: SearchStockItemsRequest,
) -> Result<SearchStockItemsQuery, DomainError> {
    let sort = Some("sku".into());
    Ok(SearchStockItemsQuery {
        sku: blank_to_none(request.sku.as_deref()),
        page: PageRequest::new(request.page, request.size, sort, SortDirection::Asc)?,
    })
}

pub fn to_reservation_response(view: ReservationView) -> ReservationResponse {
    ReservationResponse {
        id: view.id,
        sku: view.sku,
        product_name: view.product_name,
        customer_code: view.customer_code,
        quantity: view.quantity,
        note: view.note,
        created_at: view.created_at,
        updated_at: view.updated_at,
    }
}

pub fn to_stock_item_response(view: StockItemView) -> StockItemResponse {
    StockItemResponse {
        available: view.available(),
        sku: view.sku,
        product_name: view.product_name,
        on_hand: view.on_hand,
        allocated: view.allocated,
        created_at: view.created_at,
        updated_at: view.updated_at,
    }
}

pub fn to_reservation_page(
    page: PageResult<ReservationView>,
) -> PagedResponse<ReservationResponse> {
    PagedResponse::from_page(page, to_reservation_response)
}

pub fn to_stock_item_page(page: PageResult<StockItemView>) -> PagedResponse<StockItemResponse> {
    PagedResponse::from_page(page, to_stock_item_response)
}

#[cfg(test)]
mod tests {
    use chrono::DateTime;

    use super::*;

    #[test]
    fn blank_note_and_filters_become_null() {
        let command = to_place_command(PlaceReservationRequest {
            sku: Some("SKU-1".into()),
            customer_code: Some("C1".into()),
            quantity: Some(1),
            note: Some("  ".into()),
        })
        .unwrap();
        assert_eq!(command.note, None);

        let query = to_reservations_query(SearchReservationsRequest {
            sku: Some(" SKU ".into()),
            customer_code: Some(String::new()),
            size: 5,
            sort: "quantity".into(),
            direction: "DESC".into(),
            ..Default::default()
        })
        .unwrap();
        assert_eq!(query.sku.as_deref(), Some("SKU"));
        assert_eq!(query.customer_code, None);
        assert_eq!(query.page.sort_by(), Some("quantity"));
        assert_eq!(query.page.direction(), SortDirection::Desc);
    }

    #[test]
    fn stock_item_response_includes_the_available_quantity() {
        let view = StockItemView {
            sku: "SKU-1".into(),
            product_name: "Mouse".into(),
            on_hand: 10,
            allocated: 4,
            created_at: DateTime::UNIX_EPOCH,
            updated_at: DateTime::UNIX_EPOCH,
        };
        let page = to_stock_item_page(PageResult::new(vec![view], 11, 1, 10));
        assert_eq!(page.items[0].available, 6);
        assert_eq!(page.total_pages, 2);
    }
}
