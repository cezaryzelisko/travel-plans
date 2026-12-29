use crate::domain::{country_code::CountryCode, country_name::CountryName, tag::Tag};

#[derive(Debug, Clone)]
pub struct Country {
    pub name: CountryName,
    pub code: CountryCode,
    pub is_visited: bool,
    pub tags: Vec<Tag>,
}

impl Country {
    pub fn new(name: CountryName, code: CountryCode) -> Self {
        Self {
            name,
            code,
            is_visited: false,
            tags: vec![],
        }
    }

    pub fn with_tags(mut self, tags: Vec<Tag>) -> Self {
        self.tags = tags;
        self
    }
    pub fn with_is_visited(mut self, is_visited: bool) -> Self {
        self.is_visited = is_visited;
        self
    }
}
