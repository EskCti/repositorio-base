#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseCard {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub release: String,
    pub track: Option<String>,
    pub demo_link: Option<String>,
    pub project_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseEntry {
    pub id: String,
    pub idea_number: u8,
    pub title: String,
    pub summary: String,
    pub status: String,
    pub release: String,
    pub track: Option<String>,
    pub demo_link: Option<String>,
    pub readme_md: String,
    pub project_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcasePage {
    pub items: Vec<ShowcaseCard>,
    pub page: u32,
    pub per_page: u32,
    pub total: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShowcaseQuery {
    pub release: Option<String>,
    pub status: Option<String>,
    pub page: u32,
    pub per_page: u32,
}
