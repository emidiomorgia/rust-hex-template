//! Traduzione tra il contratto HTTP dei fornitori e quello del livello applicativo.
//! Normalizzazione: testi senza spazi esterni, email e categorie minuscole, paese maiuscolo,
//! categorie senza duplicati. I campi obbligatori sono gia' stati validati.

use super::request::{
    CreateSupplierRequest, PatchSupplierRequest, ReplaceSupplierRequest, SearchSuppliersRequest,
};
use super::response::SupplierResponse;
use crate::adapter::inbound::rest::response::PagedResponse;
use crate::adapter::text::{blank_to_none, trim};
use crate::application::command::supplier::{
    CreateSupplierCommand, DeleteSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::application::pagination::{PageResult, SortDirection};
use crate::application::query::supplier::{GetSupplierByIdQuery, SearchSuppliersQuery};
use crate::domain::exception::DomainError;

pub fn to_search_query(
    request: SearchSuppliersRequest,
) -> Result<SearchSuppliersQuery, DomainError> {
    Ok(SearchSuppliersQuery {
        name: blank_to_none(request.name.as_deref()),
        country: upper_or_none(request.country.as_deref()),
        category: lower_or_none(request.category.as_deref()),
        active: request.active,
        page: request.page,
        size: request.size,
        direction: SortDirection::from_string(Some(&request.direction))?,
        sort_by: Some(request.sort),
    })
}

pub fn to_get_query(id: String) -> GetSupplierByIdQuery {
    GetSupplierByIdQuery { id }
}

pub fn to_create_command(request: CreateSupplierRequest) -> CreateSupplierCommand {
    CreateSupplierCommand {
        code: request.code.as_deref().map(trim).unwrap_or_default(),
        name: request.name.as_deref().map(trim).unwrap_or_default(),
        email: lower_or_none(request.email.as_deref()).unwrap_or_default(),
        country: upper_or_none(request.country.as_deref()).unwrap_or_default(),
        categories: request.categories.map(normalize).unwrap_or_default(),
        active: request.active.unwrap_or_default(),
    }
}

pub fn to_replace_command(id: String, request: ReplaceSupplierRequest) -> ReplaceSupplierCommand {
    ReplaceSupplierCommand {
        id,
        code: request.code.as_deref().map(trim).unwrap_or_default(),
        name: request.name.as_deref().map(trim).unwrap_or_default(),
        email: lower_or_none(request.email.as_deref()).unwrap_or_default(),
        country: upper_or_none(request.country.as_deref()).unwrap_or_default(),
        categories: request.categories.map(normalize).unwrap_or_default(),
        active: request.active.unwrap_or_default(),
    }
}

pub fn to_patch_command(id: String, request: PatchSupplierRequest) -> PatchSupplierCommand {
    PatchSupplierCommand {
        id,
        code: request.code.as_deref().map(trim),
        name: request.name.as_deref().map(trim),
        email: lower_or_none(request.email.as_deref()),
        country: upper_or_none(request.country.as_deref()),
        categories: request.categories.map(normalize),
        active: request.active,
    }
}

pub fn to_delete_command(id: String) -> DeleteSupplierCommand {
    DeleteSupplierCommand { id }
}

pub fn to_response(result: SupplierResult) -> SupplierResponse {
    SupplierResponse {
        id: result.id,
        code: result.code,
        name: result.name,
        email: result.email,
        country: result.country,
        categories: result.categories,
        active: result.active,
        created_at: result.created_at,
        updated_at: result.updated_at,
    }
}

pub fn to_paged_response(page: PageResult<SupplierResult>) -> PagedResponse<SupplierResponse> {
    PagedResponse::from_page(page, to_response)
}

fn upper_or_none(value: Option<&str>) -> Option<String> {
    blank_to_none(value).map(|v| v.to_uppercase())
}

fn lower_or_none(value: Option<&str>) -> Option<String> {
    blank_to_none(value).map(|v| v.to_lowercase())
}

/// Minuscole e senza duplicati, nell'ordine d'arrivo.
fn normalize(categories: Vec<Option<String>>) -> Vec<String> {
    let mut normalized: Vec<String> = Vec::new();
    for category in categories.into_iter().flatten() {
        let category = trim(&category).to_lowercase();
        if !normalized.contains(&category) {
            normalized.push(category);
        }
    }
    normalized
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Utc};

    use super::*;

    fn some(value: &str) -> Option<String> {
        Some(value.to_owned())
    }

    #[test]
    fn search_request_to_query_normalizes_filters_and_direction() {
        let request = SearchSuppliersRequest {
            name: some("  "),
            country: some(" it "),
            category: some(" Audio "),
            active: None,
            page: 1,
            size: 5,
            sort: "code".into(),
            direction: "DESC".into(),
        };

        let query = to_search_query(request).unwrap();

        assert_eq!(query.name, None);
        assert_eq!(query.country, some("IT"));
        assert_eq!(query.category, some("audio"));
        assert_eq!(query.page, 1);
        assert_eq!(query.size, 5);
        assert_eq!(query.sort_by, some("code"));
        assert_eq!(query.direction, SortDirection::Desc);
    }

    #[test]
    fn create_request_to_command_normalizes_text_and_categories() {
        let request = CreateSupplierRequest {
            code: some(" SUP-1 "),
            name: some(" Periferiche Srl "),
            email: some(" Ordini@Periferiche.IT "),
            country: some("it"),
            categories: Some(vec![some(" Audio "), some("audio"), some("Video")]),
            active: Some(true),
        };

        let command = to_create_command(request);

        assert_eq!(command.code, "SUP-1");
        assert_eq!(command.name, "Periferiche Srl");
        assert_eq!(command.email, "ordini@periferiche.it");
        assert_eq!(command.country, "IT");
        assert_eq!(command.categories, ["audio", "video"]);
    }

    #[test]
    fn create_and_replace_without_categories_mean_empty_list() {
        let create = CreateSupplierRequest {
            code: some("S"),
            name: some("N"),
            email: some("a@b.it"),
            country: some("IT"),
            categories: None,
            active: Some(true),
        };
        let replace = ReplaceSupplierRequest {
            code: some("S"),
            name: some("N"),
            email: some("a@b.it"),
            country: some("IT"),
            categories: None,
            active: Some(true),
        };

        assert!(to_create_command(create).categories.is_empty());
        let command = to_replace_command("id-1".into(), replace);
        assert!(command.categories.is_empty());
        assert_eq!(command.id, "id-1");
    }

    #[test]
    fn patch_request_keeps_nulls() {
        let request = PatchSupplierRequest {
            name: some(" Nuovo "),
            country: some("fr"),
            ..Default::default()
        };

        let command = to_patch_command("abc".into(), request);

        assert_eq!(command.id, "abc");
        assert_eq!(command.name, some("Nuovo"));
        assert_eq!(command.country, some("FR"));
        assert_eq!(command.code, None);
        assert_eq!(command.email, None);
        assert_eq!(command.categories, None);
        assert_eq!(command.active, None);
    }

    #[test]
    fn page_result_to_paged_response() {
        let now: DateTime<Utc> = "2026-01-01T00:00:00Z".parse().unwrap();
        let result = SupplierResult {
            id: "id-1".into(),
            code: "S".into(),
            name: "N".into(),
            email: "a@b.it".into(),
            country: "IT".into(),
            categories: vec!["audio".into()],
            active: true,
            created_at: now,
            updated_at: now,
        };
        let page = PageResult::new(vec![result], 21, 0, 10);

        let response = to_paged_response(page);

        assert_eq!(response.items.len(), 1);
        assert_eq!(response.total_elements, 21);
        assert_eq!(response.total_pages, 3);
        assert_eq!(response.items[0].id, "id-1");
        assert_eq!(response.items[0].categories, ["audio"]);
    }
}
