//! Writer PDF 1.4 em streaming: emite objetos página a página e calcula os
//! offsets reais da tabela `xref`, mantendo apenas a página corrente e o mapa
//! de offsets em memória.

use std::collections::BTreeMap;
use std::pin::Pin;
use std::task::{Context, Poll};

use axum::body::Bytes;
use futures_util::Stream;
use tracing::Span;

use crate::modules::pdf::domain::layout::{
    DrawItem, LineSegment, PageLayout, ReportLayout, TextLine,
};
use crate::modules::pdf::domain::{PdfReport, ReportTemplate};
use crate::telemetry::{metrics, spans};

const PDF_HEADER: &[u8] = b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n";
const LINE_WIDTH: &str = "0.5";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Stage {
    Header,
    Pages,
    Finalize,
    Done,
}

/// Codifica o texto em WinAnsi (Latin-1 + pontuação Windows-1252 comum).
pub fn encode_winansi(text: &str) -> Vec<u8> {
    let mut output = Vec::with_capacity(text.len());
    for character in text.chars() {
        let code = character as u32;
        if code <= 0xFF {
            output.push(code as u8);
        } else {
            output.push(winansi_extra(character).unwrap_or(b'?'));
        }
    }
    output
}

fn winansi_extra(character: char) -> Option<u8> {
    Some(match character {
        '€' => 0x80,
        '‚' => 0x82,
        'ƒ' => 0x83,
        '„' => 0x84,
        '…' => 0x85,
        '†' => 0x86,
        '‡' => 0x87,
        'ˆ' => 0x88,
        '‰' => 0x89,
        'Š' => 0x8A,
        '‹' => 0x8B,
        'Œ' => 0x8C,
        'Ž' => 0x8E,
        '‘' => 0x91,
        '’' => 0x92,
        '“' => 0x93,
        '”' => 0x94,
        '•' => 0x95,
        '–' => 0x96,
        '—' => 0x97,
        '˜' => 0x98,
        '™' => 0x99,
        'š' => 0x9A,
        '›' => 0x9B,
        'œ' => 0x9C,
        'ž' => 0x9E,
        'Ÿ' => 0x9F,
        _ => return None,
    })
}

/// Aplica os escapes de literal string PDF (`\`, `(`, `)`).
pub fn escape_pdf_literal(bytes: &[u8]) -> Vec<u8> {
    let mut output = Vec::with_capacity(bytes.len());
    for &byte in bytes {
        match byte {
            b'\\' | b'(' | b')' => {
                output.push(b'\\');
                output.push(byte);
            }
            _ => output.push(byte),
        }
    }
    output
}

fn format_number(value: f32) -> String {
    if !value.is_finite() || value == 0.0 {
        return "0".to_string();
    }
    let formatted = format!("{value:.2}");
    formatted
        .trim_end_matches('0')
        .trim_end_matches('.')
        .to_string()
}

fn build_content_stream(page: &PageLayout) -> Vec<u8> {
    let mut output = Vec::new();
    output.extend_from_slice(LINE_WIDTH.as_bytes());
    output.extend_from_slice(b" w\n");
    for item in &page.items {
        match item {
            DrawItem::Text(TextLine {
                x,
                y,
                text,
                style,
                size,
            }) => {
                output.extend_from_slice(b"BT\n/");
                output.extend_from_slice(style.pdf_font_name().as_bytes());
                output.push(b' ');
                output.extend_from_slice(format_number(*size).as_bytes());
                output.extend_from_slice(b" Tf\n1 0 0 1 ");
                output.extend_from_slice(format_number(*x).as_bytes());
                output.push(b' ');
                output.extend_from_slice(format_number(*y).as_bytes());
                output.extend_from_slice(b" Tm\n(");
                let encoded = encode_winansi(text);
                output.extend_from_slice(&escape_pdf_literal(&encoded));
                output.extend_from_slice(b") Tj\nET\n");
            }
            DrawItem::Line(LineSegment { x1, y1, x2, y2 }) => {
                output.extend_from_slice(format_number(*x1).as_bytes());
                output.push(b' ');
                output.extend_from_slice(format_number(*y1).as_bytes());
                output.extend_from_slice(b" m ");
                output.extend_from_slice(format_number(*x2).as_bytes());
                output.push(b' ');
                output.extend_from_slice(format_number(*y2).as_bytes());
                output.extend_from_slice(b" l S\n");
            }
        }
    }
    output
}

struct PdfGenerator {
    layout: ReportLayout,
    template: ReportTemplate,
    chunk_bytes: usize,
    buffer: Vec<u8>,
    offsets: BTreeMap<u32, u64>,
    next_object_id: u32,
    page_objects: Vec<u32>,
    byte_offset: u64,
    stage: Stage,
    generation_done: bool,
}

impl PdfGenerator {
    fn new(report: PdfReport, chunk_bytes: usize) -> Self {
        let template = report.template();
        Self {
            layout: ReportLayout::new(report),
            template,
            chunk_bytes: chunk_bytes.max(1),
            buffer: Vec::new(),
            offsets: BTreeMap::new(),
            next_object_id: 5,
            page_objects: Vec::new(),
            byte_offset: 0,
            stage: Stage::Header,
            generation_done: false,
        }
    }

    fn append(&mut self, bytes: &[u8]) {
        self.buffer.extend_from_slice(bytes);
        self.byte_offset += bytes.len() as u64;
    }

    fn begin_object(&mut self, id: u32) {
        self.offsets.insert(id, self.byte_offset);
        self.append(format!("{id} 0 obj\n").as_bytes());
    }

    fn end_object(&mut self) {
        self.append(b"endobj\n");
    }

    fn fill_header(&mut self) {
        self.append(PDF_HEADER);

        self.begin_object(1);
        self.append(b"<< /Type /Catalog /Pages 2 0 R >>\n");
        self.end_object();

        self.begin_object(3);
        self.append(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica /Encoding /WinAnsiEncoding >>\n",
        );
        self.end_object();

        self.begin_object(4);
        self.append(
            b"<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica-Bold /Encoding /WinAnsiEncoding >>\n",
        );
        self.end_object();

        self.stage = Stage::Pages;
    }

    fn emit_page(&mut self, page: PageLayout) {
        let page_id = self.next_object_id;
        let content_id = self.next_object_id + 1;
        self.next_object_id += 2;
        self.page_objects.push(page_id);

        self.begin_object(page_id);
        self.append(
            format!(
                "<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 3 0 R /F2 4 0 R >> >> /Contents {content_id} 0 R >>\n"
            )
            .as_bytes(),
        );
        self.end_object();

        let content = build_content_stream(&page);
        self.begin_object(content_id);
        self.append(format!("<< /Length {} >>\nstream\n", content.len()).as_bytes());
        self.append(&content);
        self.append(b"\nendstream\n");
        self.end_object();
    }

    fn fill_finalize(&mut self) -> Result<(), String> {
        let kids = self
            .page_objects
            .iter()
            .map(|id| format!("{id} 0 R"))
            .collect::<Vec<_>>()
            .join(" ");
        self.begin_object(2);
        self.append(
            format!(
                "<< /Type /Pages /Kids [{kids}] /Count {} >>\n",
                self.page_objects.len()
            )
            .as_bytes(),
        );
        self.end_object();

        let xref_offset = self.byte_offset;
        let max_id = self.next_object_id - 1;
        self.append(b"xref\n");
        self.append(format!("0 {}\n", max_id + 1).as_bytes());
        self.append(b"0000000000 65535 f \n");
        for id in 1..=max_id {
            let offset = self
                .offsets
                .get(&id)
                .ok_or_else(|| format!("missing offset for object {id}"))?;
            self.append(format!("{offset:010} 00000 n \n").as_bytes());
        }
        self.append(b"trailer\n");
        self.append(format!("<< /Size {} /Root 1 0 R >>\n", max_id + 1).as_bytes());
        self.append(format!("startxref\n{xref_offset}\n%%EOF\n").as_bytes());
        Ok(())
    }

    fn fill_buffer(&mut self) -> Result<(), String> {
        loop {
            if self.buffer.len() >= self.chunk_bytes {
                return Ok(());
            }
            match self.stage {
                Stage::Header => self.fill_header(),
                Stage::Pages => match self.layout.next() {
                    Some(page) => self.emit_page(page),
                    None => self.stage = Stage::Finalize,
                },
                Stage::Finalize => {
                    self.fill_finalize()?;
                    self.stage = Stage::Done;
                    self.generation_done = true;
                }
                Stage::Done => {
                    self.generation_done = true;
                    return Ok(());
                }
            }
        }
    }

    fn next_chunk(&mut self) -> Result<Option<Vec<u8>>, String> {
        if self.buffer.is_empty() {
            if self.generation_done {
                return Ok(None);
            }
            self.fill_buffer()?;
            if self.buffer.is_empty() && self.generation_done {
                return Ok(None);
            }
        }
        let take = self.buffer.len().min(self.chunk_bytes);
        let chunk: Vec<u8> = self.buffer.drain(..take).collect();
        Ok(Some(chunk))
    }

    #[cfg(test)]
    fn is_generation_done(&self) -> bool {
        self.generation_done && self.buffer.is_empty()
    }
}

/// Stream de bytes PDF em chunks ≤ `chunk_bytes`, com métricas e tracing.
pub struct PdfChunkStream {
    generator: PdfGenerator,
    span: Span,
    finished: bool,
    recorded: bool,
}

impl std::fmt::Debug for PdfChunkStream {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter
            .debug_struct("PdfChunkStream")
            .field("template", &self.generator.template.as_str())
            .field("chunk_bytes", &self.generator.chunk_bytes)
            .finish()
    }
}

impl PdfChunkStream {
    pub fn new(report: PdfReport, chunk_bytes: usize) -> Self {
        let template = report.template().as_str();
        let generator = PdfGenerator::new(report, chunk_bytes);
        let span = tracing::info_span!(
            "pdf_generate",
            template,
            status = tracing::field::Empty,
            pages = tracing::field::Empty,
            bytes = tracing::field::Empty,
            error = tracing::field::Empty
        );
        Self {
            generator,
            span,
            finished: false,
            recorded: false,
        }
    }

    pub fn template(&self) -> ReportTemplate {
        self.generator.template
    }

    fn record(&mut self, status: &str, reason: Option<&str>) {
        if self.recorded {
            return;
        }
        self.recorded = true;
        let template = self.generator.template.as_str();
        metrics::record_pdf_document(template, status);
        if status == "completed" {
            metrics::record_pdf_bytes(template, self.generator.byte_offset);
        }
        let pages = self.generator.page_objects.len();
        let bytes = self.generator.byte_offset;
        self.span.record("status", status);
        self.span.record("pages", pages);
        self.span.record("bytes", bytes);
        if let Some(reason) = reason {
            spans::record_error(&self.span, reason);
        }
        self.span.in_scope(|| {
            tracing::info!(template, status, pages, bytes, "pdf generated");
        });
    }
}

impl Stream for PdfChunkStream {
    type Item = Result<Bytes, std::io::Error>;

    fn poll_next(self: Pin<&mut Self>, _cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        let span = this.span.clone();
        let _guard = span.enter();
        if this.finished {
            return Poll::Ready(None);
        }
        match this.generator.next_chunk() {
            Ok(Some(chunk)) => Poll::Ready(Some(Ok(Bytes::from(chunk)))),
            Ok(None) => {
                this.finished = true;
                this.record("completed", None);
                Poll::Ready(None)
            }
            Err(error) => {
                this.finished = true;
                this.record("failed", Some(&error));
                Poll::Ready(Some(Err(std::io::Error::other(error))))
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::modules::pdf::domain::{ReportInput, ReportMetadata, SectionInput, TableInput};
    use chrono::{TimeZone, Utc};
    use futures_util::StreamExt;
    use uuid::Uuid;

    fn metadata() -> ReportMetadata {
        ReportMetadata {
            generated_by: Uuid::nil(),
            generated_at: Utc.with_ymd_and_hms(2026, 12, 23, 12, 0, 0).unwrap(),
        }
    }

    fn sample_report(title: &str) -> PdfReport {
        PdfReport::create(
            ReportInput {
                title: title.to_string(),
                subtitle: Some("Resumo do portfólio".into()),
                sections: vec![SectionInput {
                    heading: "Projetos".into(),
                    paragraphs: vec!["Total de 2 projetos (ação) e \\ caminho.".into()],
                    table: Some(TableInput {
                        headers: vec!["Nome".into(), "Status".into()],
                        rows: vec![
                            vec!["Alpha".into(), "Planned".into()],
                            vec!["Beta".into(), "Completed".into()],
                        ],
                    }),
                }],
            },
            ReportTemplate::Custom,
            metadata(),
        )
        .expect("valid report")
    }

    fn collect_generator(report: PdfReport, chunk_bytes: usize) -> Vec<Vec<u8>> {
        let mut generator = PdfGenerator::new(report, chunk_bytes);
        let mut chunks = Vec::new();
        while let Some(chunk) = generator.next_chunk().expect("chunk") {
            chunks.push(chunk);
        }
        assert!(generator.is_generation_done());
        chunks
    }

    fn flatten(chunks: &[Vec<u8>]) -> Vec<u8> {
        chunks.iter().flat_map(|chunk| chunk.clone()).collect()
    }

    fn parse_startxref(pdf: &[u8]) -> usize {
        let marker = b"startxref\n";
        let position = pdf
            .windows(marker.len())
            .position(|window| window == marker)
            .expect("startxref present");
        let rest = &pdf[position + marker.len()..];
        let line_end = rest
            .iter()
            .position(|byte| *byte == b'\n')
            .expect("startxref line end");
        std::str::from_utf8(&rest[..line_end])
            .expect("utf8")
            .parse::<usize>()
            .expect("offset")
    }

    #[test]
    fn encode_winansi_preserves_accents_and_maps_punctuation() {
        let bytes = encode_winansi("Relatório — € • “ok”");
        assert_eq!(&bytes[..9], b"Relat\xF3rio");
        assert!(bytes.contains(&0x97));
        assert!(bytes.contains(&0x80));
        assert!(bytes.contains(&0x95));
        assert!(bytes.contains(&0x93));
        assert!(bytes.contains(&0x94));
        assert_eq!(encode_winansi("→"), vec![b'?']);
    }

    #[test]
    fn escape_pdf_literal_escapes_special_characters() {
        assert_eq!(escape_pdf_literal(b"a(b)\\c"), b"a\\(b\\)\\\\c".to_vec());
    }

    #[test]
    fn format_number_is_compact_and_deterministic() {
        assert_eq!(format_number(0.0), "0");
        assert_eq!(format_number(-0.0), "0");
        assert_eq!(format_number(48.0), "48");
        assert_eq!(format_number(14.5), "14.5");
        assert_eq!(format_number(12.345), "12.35");
        assert_eq!(format_number(f32::NAN), "0");
    }

    #[test]
    fn produces_valid_pdf_structure_with_xref_offsets() {
        let chunks = collect_generator(sample_report("Relatório"), 4096);
        let pdf = flatten(&chunks);

        assert!(pdf.starts_with(b"%PDF-1.4\n"));
        assert!(pdf.ends_with(b"%%EOF\n"));
        let text = String::from_utf8_lossy(&pdf);
        assert!(text.contains("/Type /Catalog"));
        assert!(text.contains("/Type /Pages"));
        assert!(text.contains("/Count 1"));
        assert!(text.contains("/Type /Page "));
        assert!(text.contains("/BaseFont /Helvetica "));
        assert!(text.contains("/BaseFont /Helvetica-Bold "));
        assert!(text.contains("/WinAnsiEncoding"));
        let title_bytes = encode_winansi("Relatório");
        assert!(pdf
            .windows(title_bytes.len())
            .any(|window| window == title_bytes.as_slice()));

        let xref_offset = parse_startxref(&pdf);
        assert!(pdf[xref_offset..].starts_with(b"xref\n"));
        let xref_tail = String::from_utf8_lossy(&pdf[xref_offset..]);
        let mut lines = xref_tail.lines();
        assert_eq!(lines.next(), Some("xref"));
        let header = lines.next().expect("xref header");
        let size: usize = header
            .split_whitespace()
            .nth(1)
            .expect("size")
            .parse()
            .expect("size number");
        assert_eq!(lines.next(), Some("0000000000 65535 f "));
        let max_id = size - 1;
        for id in 1..=max_id {
            let entry = lines.next().expect("xref entry");
            let offset: usize = entry
                .split_whitespace()
                .next()
                .expect("offset")
                .parse()
                .expect("offset number");
            let expected = format!("{id} 0 obj\n");
            assert!(
                pdf[offset..].starts_with(expected.as_bytes()),
                "object {id} offset mismatch"
            );
        }
        let trailer = xref_tail.split_once("trailer\n").expect("trailer").1;
        assert!(trailer.contains("/Root 1 0 R"));
        assert!(trailer.contains(&format!("/Size {size}")));
    }

    #[test]
    fn escapes_parentheses_and_backslashes_in_content_stream() {
        let pdf = flatten(&collect_generator(sample_report("Relatório"), 4096));
        // O texto contém "(ação)" — os parênteses literais do PDF são escapados.
        let needle = encode_winansi("Total de 2 projetos (ação) e \\ caminho.");
        let escaped = escape_pdf_literal(&needle);
        assert!(pdf
            .windows(escaped.len())
            .any(|window| window == escaped.as_slice()));
    }

    #[test]
    fn chunks_never_exceed_limit_and_concatenation_is_identical() {
        let report = sample_report("Relatório");
        let small = collect_generator(report.clone(), 37);
        assert!(small.len() > 3);
        for chunk in &small {
            assert!(!chunk.is_empty());
            assert!(chunk.len() <= 37);
        }
        let large = collect_generator(report, 1_000_000);
        assert_eq!(large.len(), 1);
        assert_eq!(flatten(&small), flatten(&large));
    }

    #[test]
    fn chunk_size_zero_is_clamped_to_one() {
        let chunks = collect_generator(sample_report("Relatório"), 0);
        assert!(chunks.iter().all(|chunk| chunk.len() == 1));
        let pdf = flatten(&chunks);
        assert!(pdf.starts_with(b"%PDF-1.4\n"));
    }

    #[test]
    fn generation_is_byte_identical_for_same_input() {
        let first = flatten(&collect_generator(sample_report("Relatório"), 512));
        let second = flatten(&collect_generator(sample_report("Relatório"), 512));
        assert_eq!(first, second);
    }

    #[test]
    fn multi_page_report_has_page_objects_for_each_page() {
        let rows: Vec<Vec<String>> = (0..80)
            .map(|index| vec![format!("Projeto {index}"), "Completed".into()])
            .collect();
        let report = PdfReport::create(
            ReportInput {
                title: "Muitas páginas".into(),
                subtitle: None,
                sections: vec![SectionInput {
                    heading: "Projetos".into(),
                    paragraphs: vec![],
                    table: Some(TableInput {
                        headers: vec!["Projeto".into(), "Status".into()],
                        rows,
                    }),
                }],
            },
            ReportTemplate::Portfolio,
            metadata(),
        )
        .unwrap();
        let pdf = flatten(&collect_generator(report, 1024));
        let text = String::from_utf8_lossy(&pdf);
        assert!(!text.contains("/Count 1 "));
        assert!(text.contains("/Count "));
        assert!(text.matches("/Type /Page ").count() > 1);
        for page in 1..=2 {
            let marker = encode_winansi(&format!("Página {page}"));
            assert!(pdf
                .windows(marker.len())
                .any(|window| window == marker.as_slice()));
        }
    }

    #[tokio::test]
    async fn stream_yields_all_bytes_and_finishes() {
        let report = sample_report("Relatório");
        let expected = flatten(&collect_generator(report.clone(), 128));
        let mut stream = PdfChunkStream::new(report, 128);
        assert_eq!(stream.template(), ReportTemplate::Custom);
        let mut collected = Vec::new();
        while let Some(item) = stream.next().await {
            let chunk = item.expect("chunk ok");
            assert!(chunk.len() <= 128);
            collected.extend_from_slice(&chunk);
        }
        assert_eq!(collected, expected);
        assert!(stream.next().await.is_none());
    }

    #[test]
    fn stream_debug_contains_template_and_chunk_size() {
        let stream = PdfChunkStream::new(sample_report("Relatório"), 256);
        let debug = format!("{stream:?}");
        assert!(debug.contains("custom"));
        assert!(debug.contains("256"));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn stream_records_span_attributes_and_error() {
        use crate::telemetry::spans::test_support::capture_logs;

        let (buffer, guard) = capture_logs();
        let mut stream = PdfChunkStream::new(sample_report("Relatório"), 512);
        while let Some(item) = stream.next().await {
            item.expect("chunk");
        }
        drop(guard);
        let generated = buffer.contents();
        let generated_lines: Vec<serde_json::Value> = generated
            .lines()
            .map(|line| serde_json::from_str(line).expect("json log"))
            .collect();
        let completion = generated_lines
            .iter()
            .find(|line| line["fields"]["message"] == "pdf generated")
            .unwrap_or_else(|| panic!("missing pdf generated log: {generated}"));
        assert_eq!(completion["span"]["name"], "pdf_generate");
        assert_eq!(completion["span"]["template"], "custom");
        assert_eq!(completion["span"]["status"], "completed");
        assert!(completion["span"]["pages"].as_u64().unwrap_or(0) >= 1);
        assert!(completion["span"]["bytes"].as_u64().unwrap_or(0) > 0);

        let (failed_buffer, failed_guard) = capture_logs();
        let mut failing = PdfChunkStream::new(sample_report("Relatório"), 512);
        failing.record("failed", Some("boom"));
        drop(failed_guard);
        let failed = failed_buffer.contents();
        let failed_lines: Vec<serde_json::Value> = failed
            .lines()
            .map(|line| serde_json::from_str(line).expect("json log"))
            .collect();
        let error_event = failed_lines
            .iter()
            .find(|line| line["fields"]["message"] == "operation failed")
            .unwrap_or_else(|| panic!("missing error log: {failed}"));
        assert_eq!(error_event["fields"]["error"], true);
        assert_eq!(error_event["fields"]["reason"], "boom");
        assert_eq!(error_event["span"]["status"], "failed");
        assert_eq!(error_event["span"]["error"], true);
    }
}
