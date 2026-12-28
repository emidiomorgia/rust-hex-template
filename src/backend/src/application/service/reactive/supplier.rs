//! Versione reattiva di `SupplierApplicationService`. Come nello stack bloccante niente transazioni:
//! ogni caso d'uso scrive un solo documento.

use std::sync::Arc;

use async_trait::async_trait;
use futures::stream::BoxStream;
use futures::{StreamExt, TryStreamExt};

use crate::application::clock::Clock;
use crate::application::command::supplier::{
    CreateSupplierCommand, DeleteSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::application::mapper::supplier as mapper;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::inbound::reactive::ReactiveSupplierUseCase;
use crate::application::port::outbound::SupplierSearchCriteria;
use crate::application::port::outbound::reactive::ReactiveSupplierRepository;
use crate::application::query::supplier::{GetSupplierByIdQuery, SearchSuppliersQuery};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

pub struct ReactiveSupplierApplicationService {
    repository: Arc<dyn ReactiveSupplierRepository>,
    clock: Arc<dyn Clock>,
}

impl ReactiveSupplierApplicationService {
    pub fn new(repository: Arc<dyn ReactiveSupplierRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repository, clock }
    }

    async fn load(&self, id: &str) -> Result<Supplier, DomainError> {
        self.repository
            .find_by_id(id)
            .await?
            .ok_or_else(|| DomainError::SupplierNotFound(id.to_owned()))
    }

    async fn ensure_code_available(
        &self,
        current: &Supplier,
        code: &str,
    ) -> Result<(), DomainError> {
        if current.code != code && self.repository.exists_by_code(code).await? {
            return Err(DomainError::DuplicateSupplierCode(code.to_owned()));
        }
        Ok(())
    }
}

fn criteria(query: &SearchSuppliersQuery) -> SupplierSearchCriteria {
    SupplierSearchCriteria {
        name: query.name.clone(),
        country: query.country.clone(),
        category: query.category.clone(),
        active: query.active,
    }
}

#[async_trait]
impl ReactiveSupplierUseCase for ReactiveSupplierApplicationService {
    async fn search(
        &self,
        query: SearchSuppliersQuery,
    ) -> Result<PageResult<SupplierResult>, DomainError> {
        let criteria = criteria(&query);
        let page = PageRequest::new(query.page, query.size, query.sort_by, query.direction)?;
        let found = self.repository.search(&criteria, &page).await?;
        Ok(found.map(mapper::to_result))
    }

    fn stream(
        &self,
        query: SearchSuppliersQuery,
    ) -> BoxStream<'static, Result<SupplierResult, DomainError>> {
        let criteria = criteria(&query);
        self.repository
            .stream(criteria, query.sort_by, query.direction)
            .map_ok(mapper::to_result)
            .boxed()
    }

    async fn get_by_id(&self, query: GetSupplierByIdQuery) -> Result<SupplierResult, DomainError> {
        self.load(&query.id).await.map(mapper::to_result)
    }

    async fn create(&self, command: CreateSupplierCommand) -> Result<SupplierResult, DomainError> {
        if self.repository.exists_by_code(&command.code).await? {
            return Err(DomainError::DuplicateSupplierCode(command.code));
        }
        let supplier = mapper::to_new_supplier(command, self.clock.now());
        self.repository.save(&supplier).await.map(mapper::to_result)
    }

    async fn replace(
        &self,
        command: ReplaceSupplierCommand,
    ) -> Result<SupplierResult, DomainError> {
        let mut supplier = self.load(&command.id).await?;
        self.ensure_code_available(&supplier, &command.code).await?;
        mapper::replace(command, self.clock.now(), &mut supplier);
        self.repository.save(&supplier).await.map(mapper::to_result)
    }

    async fn patch(&self, command: PatchSupplierCommand) -> Result<SupplierResult, DomainError> {
        let mut supplier = self.load(&command.id).await?;
        if let Some(code) = &command.code {
            self.ensure_code_available(&supplier, code).await?;
        }
        mapper::patch(command, self.clock.now(), &mut supplier);
        self.repository.save(&supplier).await.map(mapper::to_result)
    }

    async fn delete(&self, command: DeleteSupplierCommand) -> Result<(), DomainError> {
        if !self.repository.delete_by_id(&command.id).await? {
            return Err(DomainError::SupplierNotFound(command.id));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use chrono::{DateTime, Duration, Utc};

    use super::*;
    use crate::application::pagination::SortDirection;
    use crate::application::testing::MutableClock;
    use crate::application::testing::reactive_supplier::InMemoryReactiveSupplierRepository;

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    struct Fixture {
        repository: Arc<InMemoryReactiveSupplierRepository>,
        clock: Arc<MutableClock>,
        service: ReactiveSupplierApplicationService,
    }

    fn fixture() -> Fixture {
        let repository = Arc::new(InMemoryReactiveSupplierRepository::default());
        let clock = Arc::new(MutableClock::new(t0()));
        let service = ReactiveSupplierApplicationService::new(repository.clone(), clock.clone());
        Fixture {
            repository,
            clock,
            service,
        }
    }

    fn list(values: &[&str]) -> Vec<String> {
        values.iter().map(|v| (*v).to_owned()).collect()
    }

    impl Fixture {
        async fn try_create(
            &self,
            code: &str,
            name: &str,
            country: &str,
            categories: &[&str],
            active: bool,
        ) -> Result<SupplierResult, DomainError> {
            self.service
                .create(CreateSupplierCommand {
                    code: code.into(),
                    name: name.into(),
                    email: format!("{}@example.com", code.to_lowercase()),
                    country: country.into(),
                    categories: list(categories),
                    active,
                })
                .await
        }

        async fn create(
            &self,
            code: &str,
            name: &str,
            country: &str,
            categories: &[&str],
            active: bool,
        ) -> SupplierResult {
            self.try_create(code, name, country, categories, active)
                .await
                .unwrap()
        }

        async fn get(&self, id: &str) -> Result<SupplierResult, DomainError> {
            self.service
                .get_by_id(GetSupplierByIdQuery { id: id.into() })
                .await
        }
    }

    fn replace_command(
        id: &str,
        code: &str,
        name: &str,
        email: &str,
        country: &str,
        active: bool,
    ) -> ReplaceSupplierCommand {
        ReplaceSupplierCommand {
            id: id.into(),
            code: code.into(),
            name: name.into(),
            email: email.into(),
            country: country.into(),
            categories: vec![],
            active,
        }
    }

    fn empty_patch(id: &str) -> PatchSupplierCommand {
        PatchSupplierCommand {
            id: id.into(),
            code: None,
            name: None,
            email: None,
            country: None,
            categories: None,
            active: None,
        }
    }

    mod create {
        use super::*;

        #[tokio::test]
        async fn assigns_id_and_timestamps() {
            let f = fixture();
            let result = f
                .create("SUP-1", "Periferiche Srl", "IT", &["peripherals"], true)
                .await;

            assert!(!result.id.is_empty());
            assert_eq!(result.code, "SUP-1");
            assert_eq!(result.categories, list(&["peripherals"]));
            assert_eq!(result.created_at, t0());
            assert_eq!(f.repository.size(), 1);
        }

        #[tokio::test]
        async fn rejects_duplicate_code() {
            let f = fixture();
            f.create("SUP-1", "Periferiche Srl", "IT", &[], true).await;

            let error = f
                .try_create("SUP-1", "Altro", "FR", &[], true)
                .await
                .unwrap_err();
            assert!(matches!(error, DomainError::DuplicateSupplierCode(code) if code == "SUP-1"));
            assert_eq!(f.repository.size(), 1);
        }
    }

    mod get_by_id {
        use super::*;

        #[tokio::test]
        async fn returns_existing_supplier() {
            let f = fixture();
            let id = f
                .create("SUP-1", "Periferiche Srl", "IT", &[], true)
                .await
                .id;

            assert_eq!(f.get(&id).await.unwrap().name, "Periferiche Srl");
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let error = fixture().get("nope").await.unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod replace {
        use super::*;

        #[tokio::test]
        async fn overwrites_all_fields_and_updates_timestamp() {
            let f = fixture();
            let categories = ["peripherals", "audio"];
            let id = f
                .create("SUP-1", "Periferiche Srl", "IT", &categories, true)
                .await
                .id;
            let t1 = t0() + Duration::seconds(60);
            f.clock.advance(Duration::seconds(60));

            let command = replace_command(
                &id,
                "SUP-1B",
                "Periferiche Spa",
                "new@example.com",
                "FR",
                false,
            );
            let result = f.service.replace(command).await.unwrap();

            assert_eq!(result.code, "SUP-1B");
            assert_eq!(result.name, "Periferiche Spa");
            assert_eq!(result.country, "FR");
            assert!(result.categories.is_empty());
            assert!(!result.active);
            assert_eq!(result.created_at, t0());
            assert_eq!(result.updated_at, t1);
        }

        #[tokio::test]
        async fn keeping_own_code_is_allowed() {
            let f = fixture();
            let id = f
                .create("SUP-1", "Periferiche Srl", "IT", &[], true)
                .await
                .id;

            let command = replace_command(&id, "SUP-1", "Nuovo nome", "a@example.com", "IT", true);
            let result = f.service.replace(command).await.unwrap();

            assert_eq!(result.name, "Nuovo nome");
        }

        #[tokio::test]
        async fn rejects_code_of_another_supplier() {
            let f = fixture();
            f.create("SUP-1", "Primo", "IT", &[], true).await;
            let id2 = f.create("SUP-2", "Secondo", "IT", &[], true).await.id;

            let command = replace_command(&id2, "SUP-1", "Secondo", "b@example.com", "IT", true);
            let error = f.service.replace(command).await.unwrap_err();

            assert!(matches!(error, DomainError::DuplicateSupplierCode(_)));
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let command = replace_command("nope", "X", "X", "x@example.com", "IT", true);
            let error = fixture().service.replace(command).await.unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod patch {
        use super::*;

        #[tokio::test]
        async fn changes_only_provided_fields() {
            let f = fixture();
            let original = f
                .create("SUP-1", "Periferiche Srl", "IT", &["audio"], true)
                .await;
            f.clock.advance(Duration::seconds(5));

            let result = f
                .service
                .patch(PatchSupplierCommand {
                    country: Some("DE".into()),
                    active: Some(false),
                    ..empty_patch(&original.id)
                })
                .await
                .unwrap();

            assert_eq!(result.code, original.code);
            assert_eq!(result.name, original.name);
            assert_eq!(result.categories, list(&["audio"]));
            assert_eq!(result.country, "DE");
            assert!(!result.active);
            assert_eq!(result.updated_at, t0() + Duration::seconds(5));
        }

        #[tokio::test]
        async fn rejects_code_of_another_supplier() {
            let f = fixture();
            f.create("SUP-1", "Primo", "IT", &[], true).await;
            let id2 = f.create("SUP-2", "Secondo", "IT", &[], true).await.id;

            let error = f
                .service
                .patch(PatchSupplierCommand {
                    code: Some("SUP-1".into()),
                    ..empty_patch(&id2)
                })
                .await
                .unwrap_err();

            assert!(matches!(error, DomainError::DuplicateSupplierCode(_)));
        }
    }

    mod delete {
        use super::*;

        #[tokio::test]
        async fn removes_supplier() {
            let f = fixture();
            let id = f
                .create("SUP-1", "Periferiche Srl", "IT", &[], true)
                .await
                .id;

            f.service
                .delete(DeleteSupplierCommand { id })
                .await
                .unwrap();

            assert_eq!(f.repository.size(), 0);
        }

        #[tokio::test]
        async fn fails_when_missing() {
            let command = DeleteSupplierCommand { id: "nope".into() };
            let error = fixture().service.delete(command).await.unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod search {
        use super::*;

        async fn seeded() -> Fixture {
            let f = fixture();
            let both = ["peripherals", "audio"];
            f.create("A-1", "Periferiche Nord", "IT", &both, true).await;
            f.create("A-2", "Periferiche Sud", "IT", &["peripherals"], true)
                .await;
            f.create("A-3", "Audio France", "FR", &["audio"], true)
                .await;
            f.create("A-4", "Periferiche Vecchie", "IT", &["peripherals"], false)
                .await;
            f
        }

        fn all(sort_by: &str) -> SearchSuppliersQuery {
            SearchSuppliersQuery {
                name: None,
                country: None,
                category: None,
                active: None,
                page: 0,
                size: 20,
                sort_by: Some(sort_by.into()),
                direction: SortDirection::Asc,
            }
        }

        #[tokio::test]
        async fn filters_by_name_country_category_and_active() {
            let query = SearchSuppliersQuery {
                name: Some("PERIFERICHE".into()),
                country: Some("IT".into()),
                category: Some("peripherals".into()),
                active: Some(true),
                direction: SortDirection::Desc,
                ..all("name")
            };
            let page = seeded().await.service.search(query).await.unwrap();

            assert_eq!(page.total_elements, 2);
            assert_eq!(page.content[0].code, "A-2");
            assert_eq!(page.content[1].code, "A-1");
        }

        #[tokio::test]
        async fn paginates() {
            let query = SearchSuppliersQuery {
                page: 1,
                size: 3,
                ..all("code")
            };
            let page = seeded().await.service.search(query).await.unwrap();

            assert_eq!(page.total_elements, 4);
            assert_eq!(page.content[0].code, "A-4");
        }

        #[tokio::test]
        async fn stream_emits_all_matching_items_in_order() {
            let query = SearchSuppliersQuery {
                category: Some("audio".into()),
                size: 1,
                direction: SortDirection::Desc,
                ..all("code")
            };

            let items: Vec<SupplierResult> = seeded()
                .await
                .service
                .stream(query)
                .try_collect()
                .await
                .unwrap();

            let codes: Vec<_> = items.iter().map(|s| s.code.as_str()).collect();
            assert_eq!(codes, ["A-3", "A-1"]);
        }
    }
}
