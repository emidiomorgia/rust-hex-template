//! Application service dei fornitori. Nessuna transazione: ogni caso d'uso scrive un solo documento;
//! l'unicita' del codice e' garantita anche dall'indice unique, quindi una corsa produce comunque un 409.

use std::sync::Arc;

use crate::application::clock::Clock;
use crate::application::command::supplier::{
    CreateSupplierCommand, DeleteSupplierCommand, PatchSupplierCommand, ReplaceSupplierCommand,
};
use crate::application::dto::supplier::SupplierResult;
use crate::application::mapper::supplier as mapper;
use crate::application::pagination::{PageRequest, PageResult};
use crate::application::port::inbound::SupplierUseCase;
use crate::application::port::outbound::{SupplierRepository, SupplierSearchCriteria};
use crate::application::query::supplier::{GetSupplierByIdQuery, SearchSuppliersQuery};
use crate::domain::exception::DomainError;
use crate::domain::model::Supplier;

pub struct SupplierApplicationService {
    repository: Arc<dyn SupplierRepository>,
    clock: Arc<dyn Clock>,
}

impl SupplierApplicationService {
    pub fn new(repository: Arc<dyn SupplierRepository>, clock: Arc<dyn Clock>) -> Self {
        Self { repository, clock }
    }

    fn load(&self, id: &str) -> Result<Supplier, DomainError> {
        self.repository
            .find_by_id(id)?
            .ok_or_else(|| DomainError::SupplierNotFound(id.to_owned()))
    }

    fn ensure_code_available(&self, current: &Supplier, code: &str) -> Result<(), DomainError> {
        if current.code != code && self.repository.exists_by_code(code)? {
            return Err(DomainError::DuplicateSupplierCode(code.to_owned()));
        }
        Ok(())
    }
}

impl SupplierUseCase for SupplierApplicationService {
    fn search(
        &self,
        query: SearchSuppliersQuery,
    ) -> Result<PageResult<SupplierResult>, DomainError> {
        let criteria = SupplierSearchCriteria {
            name: query.name,
            country: query.country,
            category: query.category,
            active: query.active,
        };
        let page = PageRequest::new(query.page, query.size, query.sort_by, query.direction)?;
        Ok(self
            .repository
            .search(&criteria, &page)?
            .map(mapper::to_result))
    }

    fn get_by_id(&self, query: GetSupplierByIdQuery) -> Result<SupplierResult, DomainError> {
        self.load(&query.id).map(mapper::to_result)
    }

    fn create(&self, command: CreateSupplierCommand) -> Result<SupplierResult, DomainError> {
        if self.repository.exists_by_code(&command.code)? {
            return Err(DomainError::DuplicateSupplierCode(command.code));
        }
        let supplier = mapper::to_new_supplier(command, self.clock.now());
        self.repository.save(&supplier).map(mapper::to_result)
    }

    fn replace(&self, command: ReplaceSupplierCommand) -> Result<SupplierResult, DomainError> {
        let mut supplier = self.load(&command.id)?;
        self.ensure_code_available(&supplier, &command.code)?;
        mapper::replace(command, self.clock.now(), &mut supplier);
        self.repository.save(&supplier).map(mapper::to_result)
    }

    fn patch(&self, command: PatchSupplierCommand) -> Result<SupplierResult, DomainError> {
        let mut supplier = self.load(&command.id)?;
        if let Some(code) = &command.code {
            self.ensure_code_available(&supplier, code)?;
        }
        mapper::patch(command, self.clock.now(), &mut supplier);
        self.repository.save(&supplier).map(mapper::to_result)
    }

    fn delete(&self, command: DeleteSupplierCommand) -> Result<(), DomainError> {
        if !self.repository.delete_by_id(&command.id)? {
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
    use crate::application::testing::supplier::InMemorySupplierRepository;

    fn t0() -> DateTime<Utc> {
        "2026-01-01T10:00:00Z".parse().unwrap()
    }

    struct Fixture {
        repository: Arc<InMemorySupplierRepository>,
        clock: Arc<MutableClock>,
        service: SupplierApplicationService,
    }

    fn fixture() -> Fixture {
        let repository = Arc::new(InMemorySupplierRepository::new());
        let clock = Arc::new(MutableClock::new(t0()));
        let service = SupplierApplicationService::new(repository.clone(), clock.clone());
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
        fn try_create(
            &self,
            code: &str,
            name: &str,
            country: &str,
            categories: &[&str],
            active: bool,
        ) -> Result<SupplierResult, DomainError> {
            self.service.create(CreateSupplierCommand {
                code: code.into(),
                name: name.into(),
                email: format!("{}@example.com", code.to_lowercase()),
                country: country.into(),
                categories: list(categories),
                active,
            })
        }

        fn create(
            &self,
            code: &str,
            name: &str,
            country: &str,
            categories: &[&str],
            active: bool,
        ) -> SupplierResult {
            self.try_create(code, name, country, categories, active)
                .unwrap()
        }

        fn get(&self, id: &str) -> Result<SupplierResult, DomainError> {
            self.service
                .get_by_id(GetSupplierByIdQuery { id: id.into() })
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

        #[test]
        fn assigns_id_and_timestamps() {
            let f = fixture();
            let result = f.create("SUP-1", "Periferiche Srl", "IT", &["peripherals"], true);

            assert!(!result.id.is_empty());
            assert_eq!(result.code, "SUP-1");
            assert_eq!(result.categories, list(&["peripherals"]));
            assert_eq!(result.created_at, t0());
            assert_eq!(result.updated_at, t0());
            assert_eq!(f.repository.size(), 1);
        }

        #[test]
        fn rejects_duplicate_code() {
            let f = fixture();
            f.create("SUP-1", "Periferiche Srl", "IT", &[], true);

            let error = f.try_create("SUP-1", "Altro", "FR", &[], true).unwrap_err();
            assert!(matches!(error, DomainError::DuplicateSupplierCode(code) if code == "SUP-1"));
            assert_eq!(f.repository.size(), 1);
        }
    }

    mod get_by_id {
        use super::*;

        #[test]
        fn returns_existing_supplier() {
            let f = fixture();
            let id = f.create("SUP-1", "Periferiche Srl", "IT", &[], true).id;

            assert_eq!(f.get(&id).unwrap().name, "Periferiche Srl");
        }

        #[test]
        fn throws_when_missing() {
            let error = fixture().get("nope").unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod replace {
        use super::*;

        #[test]
        fn overwrites_all_fields_and_updates_timestamp() {
            let f = fixture();
            let id = f
                .create(
                    "SUP-1",
                    "Periferiche Srl",
                    "IT",
                    &["peripherals", "audio"],
                    true,
                )
                .id;
            let t1 = t0() + Duration::seconds(60);
            f.clock.advance(Duration::seconds(60));

            let result = f
                .service
                .replace(replace_command(
                    &id,
                    "SUP-1B",
                    "Periferiche Spa",
                    "new@example.com",
                    "FR",
                    false,
                ))
                .unwrap();

            assert_eq!(result.code, "SUP-1B");
            assert_eq!(result.name, "Periferiche Spa");
            assert_eq!(result.email, "new@example.com");
            assert_eq!(result.country, "FR");
            assert!(result.categories.is_empty());
            assert!(!result.active);
            assert_eq!(result.created_at, t0());
            assert_eq!(result.updated_at, t1);
        }

        #[test]
        fn keeping_own_code_is_allowed() {
            let f = fixture();
            let id = f.create("SUP-1", "Periferiche Srl", "IT", &[], true).id;

            let command = replace_command(&id, "SUP-1", "Nuovo nome", "a@example.com", "IT", true);
            let result = f.service.replace(command).unwrap();

            assert_eq!(result.name, "Nuovo nome");
        }

        #[test]
        fn rejects_code_of_another_supplier() {
            let f = fixture();
            f.create("SUP-1", "Primo", "IT", &[], true);
            let id2 = f.create("SUP-2", "Secondo", "IT", &[], true).id;

            let command = replace_command(&id2, "SUP-1", "Secondo", "b@example.com", "IT", true);
            let error = f.service.replace(command).unwrap_err();

            assert!(matches!(error, DomainError::DuplicateSupplierCode(_)));
        }

        #[test]
        fn throws_when_missing() {
            let command = replace_command("nope", "X", "X", "x@example.com", "IT", true);
            let error = fixture().service.replace(command).unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod patch {
        use super::*;

        #[test]
        fn changes_only_provided_fields() {
            let f = fixture();
            let original = f.create("SUP-1", "Periferiche Srl", "IT", &["audio"], true);
            f.clock.advance(Duration::seconds(5));

            let result = f
                .service
                .patch(PatchSupplierCommand {
                    country: Some("DE".into()),
                    active: Some(false),
                    ..empty_patch(&original.id)
                })
                .unwrap();

            assert_eq!(result.code, original.code);
            assert_eq!(result.name, original.name);
            assert_eq!(result.email, original.email);
            assert_eq!(result.categories, list(&["audio"]));
            assert_eq!(result.country, "DE");
            assert!(!result.active);
            assert_eq!(result.updated_at, t0() + Duration::seconds(5));
        }

        #[test]
        fn categories_replace_the_whole_list() {
            let f = fixture();
            let id = f
                .create("SUP-1", "Periferiche Srl", "IT", &["audio", "video"], true)
                .id;

            let result = f
                .service
                .patch(PatchSupplierCommand {
                    categories: Some(list(&["office"])),
                    ..empty_patch(&id)
                })
                .unwrap();

            assert_eq!(result.categories, list(&["office"]));
        }

        #[test]
        fn rejects_code_of_another_supplier() {
            let f = fixture();
            f.create("SUP-1", "Primo", "IT", &[], true);
            let id2 = f.create("SUP-2", "Secondo", "IT", &[], true).id;

            let error = f
                .service
                .patch(PatchSupplierCommand {
                    code: Some("SUP-1".into()),
                    ..empty_patch(&id2)
                })
                .unwrap_err();

            assert!(matches!(error, DomainError::DuplicateSupplierCode(_)));
        }
    }

    mod delete {
        use super::*;

        #[test]
        fn removes_supplier() {
            let f = fixture();
            let id = f.create("SUP-1", "Periferiche Srl", "IT", &[], true).id;

            f.service.delete(DeleteSupplierCommand { id }).unwrap();

            assert_eq!(f.repository.size(), 0);
        }

        #[test]
        fn throws_when_missing() {
            let command = DeleteSupplierCommand { id: "nope".into() };
            let error = fixture().service.delete(command).unwrap_err();
            assert!(matches!(error, DomainError::SupplierNotFound(_)));
        }
    }

    mod search {
        use super::*;

        fn seeded() -> Fixture {
            let f = fixture();
            f.create(
                "A-1",
                "Periferiche Nord",
                "IT",
                &["peripherals", "audio"],
                true,
            );
            f.create("A-2", "Periferiche Sud", "IT", &["peripherals"], true);
            f.create("A-3", "Audio France", "FR", &["audio"], true);
            f.create("A-4", "Periferiche Vecchie", "IT", &["peripherals"], false);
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

        fn codes(page: &PageResult<SupplierResult>) -> Vec<&str> {
            page.content.iter().map(|s| s.code.as_str()).collect()
        }

        #[test]
        fn filters_by_name_country_category_and_active() {
            let query = SearchSuppliersQuery {
                name: Some("PERIFERICHE".into()),
                country: Some("IT".into()),
                category: Some("peripherals".into()),
                active: Some(true),
                direction: SortDirection::Desc,
                ..all("name")
            };
            let page = seeded().service.search(query).unwrap();

            assert_eq!(page.total_elements, 2);
            assert_eq!(page.content[0].code, "A-2");
            assert_eq!(page.content[1].code, "A-1");
        }

        #[test]
        fn category_matches_any_element_of_the_list() {
            let query = SearchSuppliersQuery {
                category: Some("audio".into()),
                ..all("code")
            };
            let page = seeded().service.search(query).unwrap();

            assert_eq!(codes(&page), ["A-1", "A-3"]);
        }

        #[test]
        fn paginates() {
            let query = SearchSuppliersQuery {
                page: 1,
                size: 3,
                ..all("code")
            };
            let page = seeded().service.search(query).unwrap();

            assert_eq!(page.total_elements, 4);
            assert_eq!(page.total_pages(), 2);
            assert_eq!(page.content[0].code, "A-4");
        }

        #[test]
        fn empty_result() {
            let query = SearchSuppliersQuery {
                name: Some("inesistente".into()),
                ..all("name")
            };
            let page = seeded().service.search(query).unwrap();

            assert!(page.content.is_empty());
            assert_eq!(page.total_pages(), 0);
        }
    }
}
