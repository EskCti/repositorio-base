//! Layout puro (A4 retrato) com paginação lazy: uma página por vez, sem
//! materializar o documento inteiro.

use std::collections::VecDeque;
use std::sync::Arc;

use super::entities::PdfReport;

pub const PAGE_WIDTH: f32 = 595.0;
pub const PAGE_HEIGHT: f32 = 842.0;
pub const MARGIN: f32 = 48.0;
pub const CONTENT_LEFT: f32 = MARGIN;
pub const CONTENT_WIDTH: f32 = PAGE_WIDTH - 2.0 * MARGIN;
pub const CONTENT_TOP: f32 = PAGE_HEIGHT - MARGIN;
pub const CONTENT_BOTTOM: f32 = MARGIN;

pub const TITLE_SIZE: f32 = 16.0;
pub const SUBTITLE_SIZE: f32 = 10.0;
pub const HEADING_SIZE: f32 = 13.0;
pub const BODY_SIZE: f32 = 10.0;
pub const TABLE_FONT_SIZE: f32 = 9.0;
pub const TABLE_LINE_HEIGHT: f32 = 12.0;
pub const TABLE_PADDING: f32 = 3.0;
pub const HEADER_TEXT_SIZE: f32 = 9.0;
pub const FOOTER_TEXT_SIZE: f32 = 8.0;
pub const WIDTH_FACTOR: f32 = 0.55;
pub const HEADER_BASELINE: f32 = PAGE_HEIGHT - 28.0;
pub const HEADER_LINE_Y: f32 = PAGE_HEIGHT - 36.0;
pub const FOOTER_LINE_Y: f32 = 30.0;
pub const FOOTER_BASELINE: f32 = 18.0;

const LINE_HEIGHT_FACTOR: f32 = 1.4;
const HEADING_GAP: f32 = 10.0;
const SUBTITLE_GAP: f32 = 2.0;
const TABLE_GAP: f32 = 6.0;
const TABLE_END_GAP: f32 = 8.0;

/// Estilo de fonte built-in do PDF.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FontStyle {
    Regular,
    Bold,
}

impl FontStyle {
    pub fn pdf_font_name(&self) -> &'static str {
        match self {
            Self::Regular => "F1",
            Self::Bold => "F2",
        }
    }
}

/// Linha de texto posicionada em coordenadas PDF (origem inferior esquerda).
#[derive(Debug, Clone, PartialEq)]
pub struct TextLine {
    pub x: f32,
    pub y: f32,
    pub text: String,
    pub style: FontStyle,
    pub size: f32,
}

/// Segmento de linha (horizontal ou vertical).
#[derive(Debug, Clone, PartialEq)]
pub struct LineSegment {
    pub x1: f32,
    pub y1: f32,
    pub x2: f32,
    pub y2: f32,
}

/// Item de desenho de uma página.
#[derive(Debug, Clone, PartialEq)]
pub enum DrawItem {
    Text(TextLine),
    Line(LineSegment),
}

/// Página renderizada (itens já em coordenadas PDF).
#[derive(Debug, Clone, PartialEq, Default)]
pub struct PageLayout {
    pub page_number: u32,
    pub items: Vec<DrawItem>,
}

impl PageLayout {
    pub fn text_lines(&self) -> impl Iterator<Item = &TextLine> {
        self.items.iter().filter_map(|item| match item {
            DrawItem::Text(line) => Some(line),
            DrawItem::Line(_) => None,
        })
    }
}

/// Estimativa determinística e conservadora de largura do texto.
pub fn text_width(text: &str, size: f32) -> f32 {
    text.chars().count() as f32 * size * WIDTH_FACTOR
}

/// Quebra o texto em linhas por palavra; palavras maiores que a largura são
/// quebradas por caractere.
pub fn wrap_text(text: &str, max_width: f32, size: f32) -> Vec<String> {
    let max_chars = ((max_width / (size * WIDTH_FACTOR)).floor() as usize).max(1);
    let mut lines = Vec::new();
    let mut current = String::new();

    for word in text.split_whitespace() {
        let word_chars: Vec<char> = word.chars().collect();
        if word_chars.len() > max_chars {
            if !current.is_empty() {
                lines.push(std::mem::take(&mut current));
            }
            let mut start = 0;
            while start < word_chars.len() {
                let end = (start + max_chars).min(word_chars.len());
                let chunk: String = word_chars[start..end].iter().collect();
                if end == word_chars.len() {
                    current = chunk;
                } else {
                    lines.push(chunk);
                }
                start = end;
            }
            continue;
        }

        let current_length = current.chars().count();
        if current.is_empty() {
            current = word.to_string();
        } else if current_length + 1 + word_chars.len() <= max_chars {
            current.push(' ');
            current.push_str(word);
        } else {
            lines.push(std::mem::take(&mut current));
            current = word.to_string();
        }
    }

    if !current.is_empty() {
        lines.push(current);
    }
    if lines.is_empty() {
        lines.push(String::new());
    }
    lines
}

/// Trunca o texto com `...` para caber em uma única linha.
pub fn fit_text(text: &str, max_width: f32, size: f32) -> String {
    let max_chars = ((max_width / (size * WIDTH_FACTOR)).floor() as usize).max(1);
    let chars: Vec<char> = text.chars().collect();
    if chars.len() <= max_chars {
        return text.to_string();
    }
    if max_chars <= 3 {
        return chars.into_iter().take(max_chars).collect();
    }
    let mut truncated: String = chars.into_iter().take(max_chars - 3).collect();
    truncated.push_str("...");
    truncated
}

enum FlowItem {
    Text {
        text: String,
        style: FontStyle,
        size: f32,
        gap_before: f32,
    },
    TableHeader {
        cells: Vec<Vec<String>>,
        col_width: f32,
    },
    TableRow {
        cells: Vec<Vec<String>>,
        col_width: f32,
    },
    TableEnd,
}

enum TableState {
    NotStarted,
    InRows { next_row: usize },
    Done,
}

struct FlowIter {
    report: Arc<PdfReport>,
    pending: VecDeque<FlowItem>,
    initialized: bool,
    section_index: usize,
    heading_done: bool,
    paragraph_index: usize,
    table_state: TableState,
}

impl FlowIter {
    fn new(report: Arc<PdfReport>) -> Self {
        Self {
            report,
            pending: VecDeque::new(),
            initialized: false,
            section_index: 0,
            heading_done: false,
            paragraph_index: 0,
            table_state: TableState::NotStarted,
        }
    }

    fn fill(&mut self) -> bool {
        if !self.initialized {
            self.initialized = true;
            for line in wrap_text(self.report.title().as_str(), CONTENT_WIDTH, TITLE_SIZE) {
                self.pending.push_back(FlowItem::Text {
                    text: line,
                    style: FontStyle::Bold,
                    size: TITLE_SIZE,
                    gap_before: 0.0,
                });
            }
            if let Some(subtitle) = self.report.subtitle() {
                let mut first = true;
                for line in wrap_text(subtitle.as_str(), CONTENT_WIDTH, SUBTITLE_SIZE) {
                    self.pending.push_back(FlowItem::Text {
                        text: line,
                        style: FontStyle::Regular,
                        size: SUBTITLE_SIZE,
                        gap_before: if first { SUBTITLE_GAP } else { 0.0 },
                    });
                    first = false;
                }
            }
            return true;
        }

        while self.section_index < self.report.sections().len() {
            let section = &self.report.sections()[self.section_index];

            if !self.heading_done {
                self.heading_done = true;
                let mut first = true;
                for line in wrap_text(section.heading().as_str(), CONTENT_WIDTH, HEADING_SIZE) {
                    self.pending.push_back(FlowItem::Text {
                        text: line,
                        style: FontStyle::Bold,
                        size: HEADING_SIZE,
                        gap_before: if first { HEADING_GAP } else { 0.0 },
                    });
                    first = false;
                }
                return true;
            }

            if self.paragraph_index < section.paragraphs().len() {
                let paragraph = &section.paragraphs()[self.paragraph_index];
                self.paragraph_index += 1;
                for line in wrap_text(paragraph.as_str(), CONTENT_WIDTH, BODY_SIZE) {
                    self.pending.push_back(FlowItem::Text {
                        text: line,
                        style: FontStyle::Regular,
                        size: BODY_SIZE,
                        gap_before: 0.0,
                    });
                }
                return true;
            }

            if let Some(table) = section.table() {
                let col_width = CONTENT_WIDTH / table.headers().len() as f32;
                let cell_width = (col_width - 2.0 * TABLE_PADDING).max(1.0);
                match std::mem::replace(&mut self.table_state, TableState::NotStarted) {
                    TableState::NotStarted => {
                        self.table_state = TableState::InRows { next_row: 0 };
                        let cells = table
                            .headers()
                            .iter()
                            .map(|header| wrap_text(header.as_str(), cell_width, TABLE_FONT_SIZE))
                            .collect();
                        self.pending
                            .push_back(FlowItem::TableHeader { cells, col_width });
                        return true;
                    }
                    TableState::InRows { next_row } => {
                        if next_row < table.rows().len() {
                            let row = &table.rows()[next_row];
                            self.table_state = TableState::InRows {
                                next_row: next_row + 1,
                            };
                            let cells = row
                                .iter()
                                .map(|cell| wrap_text(cell.as_str(), cell_width, TABLE_FONT_SIZE))
                                .collect();
                            self.pending
                                .push_back(FlowItem::TableRow { cells, col_width });
                            return true;
                        }
                        self.table_state = TableState::Done;
                        self.pending.push_back(FlowItem::TableEnd);
                        return true;
                    }
                    TableState::Done => {
                        self.table_state = TableState::Done;
                    }
                }
            }

            self.section_index += 1;
            self.heading_done = false;
            self.paragraph_index = 0;
            self.table_state = TableState::NotStarted;
        }

        false
    }
}

impl Iterator for FlowIter {
    type Item = FlowItem;

    fn next(&mut self) -> Option<Self::Item> {
        loop {
            if let Some(item) = self.pending.pop_front() {
                return Some(item);
            }
            if !self.fill() {
                return None;
            }
        }
    }
}

fn row_height(cells: &[Vec<String>]) -> f32 {
    let max_lines = cells.iter().map(Vec::len).max().unwrap_or(1).max(1);
    max_lines as f32 * TABLE_LINE_HEIGHT + 2.0 * TABLE_PADDING
}

/// Iterador lazy de páginas do relatório.
pub struct ReportLayout {
    report: Arc<PdfReport>,
    flow: FlowIter,
    page_number: u32,
    page: PageLayout,
    cursor_y: f32,
    page_has_content: bool,
    active_table_header: Option<(Vec<Vec<String>>, f32)>,
    finished: bool,
}

impl ReportLayout {
    pub fn new(report: PdfReport) -> Self {
        let report = Arc::new(report);
        Self {
            report: Arc::clone(&report),
            flow: FlowIter::new(report),
            page_number: 0,
            page: PageLayout::default(),
            cursor_y: CONTENT_TOP,
            page_has_content: false,
            active_table_header: None,
            finished: false,
        }
    }

    fn start_page(&mut self) {
        self.page_number += 1;
        let title = self.report.title().as_str();
        let mut items = Vec::new();
        items.push(DrawItem::Text(TextLine {
            x: CONTENT_LEFT,
            y: HEADER_BASELINE,
            text: fit_text(title, CONTENT_WIDTH, HEADER_TEXT_SIZE),
            style: FontStyle::Regular,
            size: HEADER_TEXT_SIZE,
        }));
        items.push(DrawItem::Line(LineSegment {
            x1: CONTENT_LEFT,
            y1: HEADER_LINE_Y,
            x2: CONTENT_LEFT + CONTENT_WIDTH,
            y2: HEADER_LINE_Y,
        }));
        items.push(DrawItem::Line(LineSegment {
            x1: CONTENT_LEFT,
            y1: FOOTER_LINE_Y,
            x2: CONTENT_LEFT + CONTENT_WIDTH,
            y2: FOOTER_LINE_Y,
        }));
        items.push(DrawItem::Text(TextLine {
            x: CONTENT_LEFT,
            y: FOOTER_BASELINE,
            text: format!(
                "{} - Página {}",
                fit_text(title, CONTENT_WIDTH * 0.7, FOOTER_TEXT_SIZE),
                self.page_number
            ),
            style: FontStyle::Regular,
            size: FOOTER_TEXT_SIZE,
        }));
        self.page = PageLayout {
            page_number: self.page_number,
            items,
        };
        self.cursor_y = CONTENT_TOP;
        self.page_has_content = false;
    }

    fn take_page(&mut self) -> PageLayout {
        self.page_has_content = false;
        std::mem::take(&mut self.page)
    }

    fn place_text(&mut self, text: String, style: FontStyle, size: f32) {
        let baseline = self.cursor_y - size;
        self.page.items.push(DrawItem::Text(TextLine {
            x: CONTENT_LEFT,
            y: baseline,
            text,
            style,
            size,
        }));
        self.cursor_y -= size * LINE_HEIGHT_FACTOR;
        self.page_has_content = true;
    }

    fn place_table_row(
        &mut self,
        cells: &[Vec<String>],
        col_width: f32,
        height: f32,
        style: FontStyle,
    ) {
        let row_top = self.cursor_y;
        let row_bottom = row_top - height;
        self.page.items.push(DrawItem::Line(LineSegment {
            x1: CONTENT_LEFT,
            y1: row_bottom,
            x2: CONTENT_LEFT + CONTENT_WIDTH,
            y2: row_bottom,
        }));
        for column in 0..=cells.len() {
            let x = CONTENT_LEFT + column as f32 * col_width;
            self.page.items.push(DrawItem::Line(LineSegment {
                x1: x,
                y1: row_top,
                x2: x,
                y2: row_bottom,
            }));
        }
        for (column, lines) in cells.iter().enumerate() {
            let x = CONTENT_LEFT + column as f32 * col_width + TABLE_PADDING;
            for (line_index, line) in lines.iter().enumerate() {
                let y = row_top
                    - TABLE_PADDING
                    - TABLE_FONT_SIZE
                    - line_index as f32 * TABLE_LINE_HEIGHT;
                self.page.items.push(DrawItem::Text(TextLine {
                    x,
                    y,
                    text: line.clone(),
                    style,
                    size: TABLE_FONT_SIZE,
                }));
            }
        }
        self.cursor_y = row_bottom;
        self.page_has_content = true;
    }
}

impl Iterator for ReportLayout {
    type Item = PageLayout;

    fn next(&mut self) -> Option<Self::Item> {
        if self.finished {
            return None;
        }
        loop {
            let Some(item) = self.flow.next() else {
                self.finished = true;
                if self.page_number == 0 || !self.page_has_content {
                    return None;
                }
                return Some(self.take_page());
            };

            match item {
                FlowItem::TableEnd => {
                    self.active_table_header = None;
                    if self.page_number > 0 && self.page_has_content {
                        self.cursor_y -= TABLE_END_GAP;
                    }
                }
                FlowItem::Text {
                    text,
                    style,
                    size,
                    gap_before,
                } => {
                    if self.page_number == 0 {
                        self.start_page();
                    }
                    let height = size * LINE_HEIGHT_FACTOR;
                    let gap = if self.page_has_content {
                        gap_before
                    } else {
                        0.0
                    };
                    if self.page_has_content && self.cursor_y - gap - height < CONTENT_BOTTOM {
                        let finished_page = self.take_page();
                        self.start_page();
                        self.place_text(text, style, size);
                        return Some(finished_page);
                    }
                    self.cursor_y -= gap;
                    self.place_text(text, style, size);
                }
                FlowItem::TableHeader { cells, col_width } => {
                    if self.page_number == 0 {
                        self.start_page();
                    }
                    let height = row_height(&cells);
                    let gap = if self.page_has_content {
                        TABLE_GAP
                    } else {
                        0.0
                    };
                    if self.page_has_content && self.cursor_y - gap - height < CONTENT_BOTTOM {
                        let finished_page = self.take_page();
                        self.start_page();
                        self.place_table_row(&cells, col_width, height, FontStyle::Bold);
                        self.active_table_header = Some((cells, col_width));
                        return Some(finished_page);
                    }
                    self.cursor_y -= gap;
                    self.place_table_row(&cells, col_width, height, FontStyle::Bold);
                    self.active_table_header = Some((cells, col_width));
                }
                FlowItem::TableRow { cells, col_width } => {
                    if self.page_number == 0 {
                        self.start_page();
                    }
                    let height = row_height(&cells);
                    if self.page_has_content && self.cursor_y - height < CONTENT_BOTTOM {
                        let finished_page = self.take_page();
                        self.start_page();
                        if let Some((header_cells, header_col_width)) =
                            self.active_table_header.clone()
                        {
                            let header_height = row_height(&header_cells);
                            self.place_table_row(
                                &header_cells,
                                header_col_width,
                                header_height,
                                FontStyle::Bold,
                            );
                        }
                        self.place_table_row(&cells, col_width, height, FontStyle::Regular);
                        return Some(finished_page);
                    }
                    self.place_table_row(&cells, col_width, height, FontStyle::Regular);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::pdf::domain::entities::{
        PdfReport, ReportInput, ReportMetadata, ReportTemplate, SectionInput, TableInput,
    };
    use chrono::{TimeZone, Utc};
    use uuid::Uuid;

    fn metadata() -> ReportMetadata {
        ReportMetadata {
            generated_by: Uuid::nil(),
            generated_at: Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap(),
        }
    }

    fn report_with(sections: Vec<SectionInput>) -> PdfReport {
        PdfReport::create(
            ReportInput {
                title: "Relatório".into(),
                subtitle: None,
                sections,
            },
            ReportTemplate::Custom,
            metadata(),
        )
        .expect("valid report")
    }

    fn table(headers: Vec<&str>, rows: Vec<Vec<&str>>) -> TableInput {
        TableInput {
            headers: headers.into_iter().map(str::to_string).collect(),
            rows: rows
                .into_iter()
                .map(|row| row.into_iter().map(str::to_string).collect())
                .collect(),
        }
    }

    #[test]
    fn wrap_text_breaks_by_words_and_splits_long_words() {
        let lines = wrap_text("um dois tres quatro", 40.0, 10.0);
        // max_chars = floor(40 / 5.5) = 7
        assert_eq!(lines, vec!["um dois", "tres", "quatro"]);

        let split = wrap_text("abcdefghij", 27.5, 10.0);
        // max_chars = 5
        assert_eq!(split, vec!["abcde", "fghij"]);

        let empty = wrap_text("   ", 100.0, 10.0);
        assert_eq!(empty, vec![""]);
    }

    #[test]
    fn wrap_text_keeps_max_chars_respected() {
        let text = "palavra ".repeat(40);
        for line in wrap_text(&text, CONTENT_WIDTH, BODY_SIZE) {
            let max_chars = (CONTENT_WIDTH / (BODY_SIZE * WIDTH_FACTOR)).floor() as usize;
            assert!(line.chars().count() <= max_chars);
        }
    }

    #[test]
    fn fit_text_truncates_with_ellipsis() {
        assert_eq!(fit_text("curto", 100.0, 10.0), "curto");
        assert_eq!(fit_text("abcdefghij", 27.5, 10.0), "ab...");
        assert_eq!(fit_text("abcdefghij", 16.5, 10.0), "abc");
        assert_eq!(fit_text("abcdefghij", 1.0, 10.0), "a");
    }

    #[test]
    fn first_page_has_header_footer_and_title() {
        let report = report_with(vec![SectionInput {
            heading: "Projetos".into(),
            paragraphs: vec!["Linha de parágrafo.".into()],
            table: None,
        }]);
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        assert_eq!(pages.len(), 1);
        let page = &pages[0];
        assert_eq!(page.page_number, 1);
        let texts: Vec<&str> = page.text_lines().map(|line| line.text.as_str()).collect();
        assert!(texts.contains(&"Relatório"));
        assert!(texts.contains(&"Relatório - Página 1"));
        assert!(texts.contains(&"Projetos"));
        assert!(texts.contains(&"Linha de parágrafo."));
        assert!(page
            .items
            .iter()
            .any(|item| matches!(item, DrawItem::Line(_))));
    }

    #[test]
    fn long_content_paginates_with_sequential_page_numbers() {
        let paragraphs: Vec<String> = (0..120)
            .map(|index| format!("Parágrafo {index} com texto suficiente para ocupar uma linha."))
            .collect();
        let report = report_with(vec![SectionInput {
            heading: "Longo".into(),
            paragraphs,
            table: None,
        }]);
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        assert!(pages.len() > 1);
        for (index, page) in pages.iter().enumerate() {
            assert_eq!(page.page_number as usize, index + 1);
            let footer = format!("Relatório - Página {}", index + 1);
            assert!(page.text_lines().any(|line| line.text == footer));
            assert!(page
                .text_lines()
                .any(|line| line.text == "Relatório" && line.y == HEADER_BASELINE));
        }
    }

    #[test]
    fn table_header_is_repeated_on_new_pages() {
        let rows: Vec<Vec<String>> = (0..80)
            .map(|index| vec![format!("Projeto {index}"), "Completed".to_string()])
            .collect();
        let report = report_with(vec![SectionInput {
            heading: "Projetos".into(),
            paragraphs: vec![],
            table: Some(TableInput {
                headers: vec!["Projeto".into(), "Status".into()],
                rows,
            }),
        }]);
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        assert!(pages.len() > 1);
        for page in &pages {
            let header_occurrences = page
                .text_lines()
                .filter(|line| line.text == "Projeto" && line.style == FontStyle::Bold)
                .count();
            assert_eq!(header_occurrences, 1, "page {}", page.page_number);
            assert!(page
                .text_lines()
                .any(|line| line.text == "Status" && line.style == FontStyle::Bold));
            assert!(page
                .text_lines()
                .any(|line| line.text.starts_with("Projeto ")));
        }
    }

    #[test]
    fn empty_table_renders_header_only() {
        let report = report_with(vec![SectionInput {
            heading: "Vazia".into(),
            paragraphs: vec!["Sem linhas.".into()],
            table: Some(table(vec!["Coluna"], vec![])),
        }]);
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        let texts: Vec<&str> = pages[0]
            .text_lines()
            .map(|line| line.text.as_str())
            .collect();
        assert!(texts.contains(&"Coluna"));
        assert!(texts.contains(&"Sem linhas."));
    }

    #[test]
    fn wrapped_table_cells_increase_row_height_and_use_bold_header() {
        let report = report_with(vec![SectionInput {
            heading: "Tabela".into(),
            paragraphs: vec![],
            table: Some(table(
                vec!["Descrição"],
                vec![vec!["palavra ".repeat(20).trim()]],
            )),
        }]);
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        let text_lines: Vec<&TextLine> = pages[0].text_lines().collect();
        assert!(text_lines
            .iter()
            .any(|line| line.text == "Descrição" && line.style == FontStyle::Bold));
        assert!(text_lines
            .iter()
            .any(|line| line.style == FontStyle::Regular && line.size == TABLE_FONT_SIZE));
        assert!(
            pages[0]
                .items
                .iter()
                .filter(|item| matches!(item, DrawItem::Line(_)))
                .count()
                > 2
        );
    }

    #[test]
    fn subtitle_and_multiple_sections_render_in_order() {
        let report = PdfReport::create(
            ReportInput {
                title: "Título".into(),
                subtitle: Some("Subtítulo".into()),
                sections: vec![
                    SectionInput {
                        heading: "Primeira".into(),
                        paragraphs: vec!["A".into()],
                        table: Some(table(vec!["H"], vec![vec!["C"]])),
                    },
                    SectionInput {
                        heading: "Segunda".into(),
                        paragraphs: vec!["B".into()],
                        table: None,
                    },
                ],
            },
            ReportTemplate::Portfolio,
            metadata(),
        )
        .unwrap();
        let pages: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        let texts: Vec<String> = pages
            .iter()
            .flat_map(|page| page.text_lines().map(|line| line.text.clone()))
            .collect();
        let position = |needle: &str| {
            texts
                .iter()
                .position(|text| text == needle)
                .unwrap_or_else(|| panic!("missing {needle}"))
        };
        assert!(position("Título") < position("Subtítulo"));
        assert!(position("Subtítulo") < position("Primeira"));
        assert!(position("Primeira") < position("A"));
        assert!(position("A") < position("C"));
        assert!(position("C") < position("Segunda"));
        assert!(position("Segunda") < position("B"));
    }

    #[test]
    fn layout_is_deterministic() {
        let report = report_with(vec![SectionInput {
            heading: "Determinismo".into(),
            paragraphs: vec!["parágrafo".into()],
            table: Some(table(vec!["A", "B"], vec![vec!["1", "2"]])),
        }]);
        let first: Vec<PageLayout> = ReportLayout::new(report.clone()).collect();
        let second: Vec<PageLayout> = ReportLayout::new(report).collect();
        assert_eq!(first, second);
    }

    #[test]
    fn font_names_and_text_width() {
        assert_eq!(FontStyle::Regular.pdf_font_name(), "F1");
        assert_eq!(FontStyle::Bold.pdf_font_name(), "F2");
        assert_eq!(text_width("abcd", 10.0), 22.0);
    }
}
