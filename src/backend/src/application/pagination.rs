use crate::domain::exception::DomainError;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortDirection {
    #[default]
    Asc,
    Desc,
}

impl SortDirection {
    /// Assente o vuota: `Asc`.
    pub fn from_string(value: Option<&str>) -> Result<Self, DomainError> {
        match value.map(str::trim) {
            None | Some("") => Ok(Self::Asc),
            Some(v) if v.eq_ignore_ascii_case("asc") => Ok(Self::Asc),
            Some(v) if v.eq_ignore_ascii_case("desc") => Ok(Self::Desc),
            Some(v) => Err(DomainError::InvalidArgument(format!(
                "Invalid sort direction '{v}'"
            ))),
        }
    }
}

/// Richiesta di paginazione indipendente dalla tecnologia di persistenza. `page` parte da 0.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PageRequest {
    page: i32,
    size: i32,
    sort_by: Option<String>,
    direction: SortDirection,
}

impl PageRequest {
    pub fn new(
        page: i32,
        size: i32,
        sort_by: Option<String>,
        direction: SortDirection,
    ) -> Result<Self, DomainError> {
        if page < 0 {
            return Err(DomainError::InvalidArgument("page must be >= 0".into()));
        }
        if size < 1 {
            return Err(DomainError::InvalidArgument("size must be >= 1".into()));
        }
        Ok(Self {
            page,
            size,
            sort_by,
            direction,
        })
    }

    pub fn page(&self) -> i32 {
        self.page
    }

    pub fn size(&self) -> i32 {
        self.size
    }

    /// Campo logico di ordinamento; l'adapter lo confronta con la propria whitelist.
    pub fn sort_by(&self) -> Option<&str> {
        self.sort_by.as_deref()
    }

    pub fn direction(&self) -> SortDirection {
        self.direction
    }

    /// Righe da saltare.
    pub fn offset(&self) -> i64 {
        i64::from(self.page) * i64::from(self.size)
    }
}

/// Pagina di risultati, usata sia dalle port di uscita sia da quelle di ingresso.
#[derive(Debug, Clone, PartialEq)]
pub struct PageResult<T> {
    pub content: Vec<T>,
    pub total_elements: i64,
    pub page: i32,
    pub size: i32,
}

impl<T> PageResult<T> {
    pub fn new(content: Vec<T>, total_elements: i64, page: i32, size: i32) -> Self {
        Self {
            content,
            total_elements,
            page,
            size,
        }
    }

    pub fn total_pages(&self) -> i32 {
        if self.size == 0 {
            return 0;
        }
        (self.total_elements as f64 / f64::from(self.size)).ceil() as i32
    }

    pub fn map<R>(self, mapper: impl FnMut(T) -> R) -> PageResult<R> {
        PageResult {
            content: self.content.into_iter().map(mapper).collect(),
            total_elements: self.total_elements,
            page: self.page,
            size: self.size,
        }
    }
}
