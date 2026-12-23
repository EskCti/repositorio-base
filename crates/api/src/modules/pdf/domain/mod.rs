pub mod entities;
pub mod layout;
pub mod ports;
pub mod value_objects;

pub use entities::{
    PdfReport, ReportInput, ReportMetadata, ReportSection, ReportTemplate, SectionInput, TableInput,
};
pub use layout::{DrawItem, FontStyle, LineSegment, PageLayout, ReportLayout, TextLine};
pub use ports::{PortfolioProject, PortfolioReportSource, PortfolioSnapshot, StatusCount};
pub use value_objects::{
    ParagraphText, ReportSubtitle, ReportTable, ReportTitle, SectionHeading, TableCell, TableHeader,
};

/// Erro de infraestrutura propagado ao HTTP como 500.
pub const DATABASE_ERROR: &str = "database error";
