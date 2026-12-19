use std::collections::HashSet;

use quick_xml::events::{BytesStart, Event};
use quick_xml::Reader;
use shared_kernel::{DomainErrors, DomainResult};

use super::{
    decode_utf8, row_limit_error, validate_order_header, validate_order_item, RawItemFields,
    RawOrderFields, ValidOrderHeader,
};
use crate::modules::bulk::domain::{
    BulkOrder, BulkOrderItem, BulkRowError, FileFormat, JobId, OrderFileParser, ParsedOrderFile,
    RowNumber,
};

#[derive(Debug, Clone, Copy, Default)]
pub struct XmlOrderParser;

struct XmlPedidoDraft {
    job_id: JobId,
    row_number: RowNumber,
    header: Option<ValidOrderHeader>,
    items: Vec<BulkOrderItem>,
    item_elements: usize,
    errors: Vec<BulkRowError>,
    in_itens: bool,
    item_open: bool,
}

impl OrderFileParser for XmlOrderParser {
    fn format(&self) -> FileFormat {
        FileFormat::Xml
    }

    fn parse(
        &self,
        job_id: &JobId,
        content: &[u8],
        max_rows: usize,
    ) -> DomainResult<ParsedOrderFile> {
        let text = decode_utf8(content, "XML")?;
        if text.trim().is_empty() {
            return Err(DomainErrors::single("XML file is empty"));
        }
        if contains_forbidden_declaration(text) {
            return Err(DomainErrors::single(
                "XML DTD/ENTITY declarations are not allowed",
            ));
        }

        let mut reader = Reader::from_str(text);
        reader.config_mut().trim_text(true);

        let mut root_seen = false;
        let mut root_open = false;
        let mut root_closed = false;
        let mut total_rows = 0_i64;
        let mut success_rows = 0_i64;
        let mut current: Option<XmlPedidoDraft> = None;
        let mut seen_orders: HashSet<(String, String)> = HashSet::new();
        let mut orders: Vec<BulkOrder> = Vec::new();
        let mut errors: Vec<BulkRowError> = Vec::new();

        loop {
            let event = reader
                .read_event()
                .map_err(|error| DomainErrors::single(format!("invalid XML: {error}")))?;
            match event {
                Event::Start(start) => match start.name().as_ref() {
                    b"pedidos" => {
                        if root_seen || root_closed {
                            return Err(unexpected_element(&start));
                        }
                        root_seen = true;
                        root_open = true;
                    }
                    b"pedido" => {
                        if !root_open || root_closed {
                            return Err(unexpected_element(&start));
                        }
                        if current.is_some() {
                            return Err(DomainErrors::single(
                                "nested <pedido> elements are not allowed",
                            ));
                        }
                        let row_number = next_row_number(&mut total_rows, max_rows)?;
                        let attributes = decode_attributes(&start)?;
                        current = Some(create_draft(job_id, row_number, &attributes));
                    }
                    b"itens" => {
                        let draft = current.as_mut().ok_or_else(|| unexpected_element(&start))?;
                        if draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single("unexpected nested <itens> element"));
                        }
                        draft.in_itens = true;
                    }
                    b"item" => {
                        let attributes = decode_attributes(&start)?;
                        let draft = current.as_mut().ok_or_else(|| unexpected_element(&start))?;
                        if !draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single(
                                "unexpected <item> element outside <itens>",
                            ));
                        }
                        draft.item_open = true;
                        add_item(draft, &attributes);
                    }
                    _ => return Err(unexpected_element(&start)),
                },
                Event::Empty(empty) => match empty.name().as_ref() {
                    b"pedidos" => {
                        if root_seen || root_closed {
                            return Err(unexpected_element(&empty));
                        }
                        root_seen = true;
                        root_closed = true;
                    }
                    b"pedido" => {
                        if !root_open || root_closed || current.is_some() {
                            return Err(unexpected_element(&empty));
                        }
                        let row_number = next_row_number(&mut total_rows, max_rows)?;
                        let attributes = decode_attributes(&empty)?;
                        let draft = create_draft(job_id, row_number, &attributes);
                        finish_pedido(
                            draft,
                            &mut seen_orders,
                            &mut orders,
                            &mut errors,
                            &mut success_rows,
                        );
                    }
                    b"itens" => {
                        let draft = current.as_mut().ok_or_else(|| unexpected_element(&empty))?;
                        if draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single("unexpected nested <itens> element"));
                        }
                    }
                    b"item" => {
                        let attributes = decode_attributes(&empty)?;
                        let draft = current.as_mut().ok_or_else(|| unexpected_element(&empty))?;
                        if !draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single(
                                "unexpected <item> element outside <itens>",
                            ));
                        }
                        add_item(draft, &attributes);
                    }
                    _ => return Err(unexpected_element(&empty)),
                },
                Event::End(end) => match end.name().as_ref() {
                    b"pedidos" => {
                        if !root_open || root_closed {
                            return Err(DomainErrors::single("unexpected </pedidos> element"));
                        }
                        if current.is_some() {
                            return Err(DomainErrors::single(
                                "invalid XML: unclosed <pedido> element",
                            ));
                        }
                        root_open = false;
                        root_closed = true;
                    }
                    b"pedido" => {
                        let draft = current
                            .take()
                            .ok_or_else(|| DomainErrors::single("unexpected </pedido> element"))?;
                        if draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single(
                                "invalid XML: unclosed <itens> or <item> element",
                            ));
                        }
                        finish_pedido(
                            draft,
                            &mut seen_orders,
                            &mut orders,
                            &mut errors,
                            &mut success_rows,
                        );
                    }
                    b"itens" => {
                        let draft = current
                            .as_mut()
                            .ok_or_else(|| DomainErrors::single("unexpected </itens> element"))?;
                        if !draft.in_itens || draft.item_open {
                            return Err(DomainErrors::single("unexpected </itens> element"));
                        }
                        draft.in_itens = false;
                    }
                    b"item" => {
                        let draft = current
                            .as_mut()
                            .ok_or_else(|| DomainErrors::single("unexpected </item> element"))?;
                        if !draft.item_open {
                            return Err(DomainErrors::single("unexpected </item> element"));
                        }
                        draft.item_open = false;
                    }
                    _ => {
                        return Err(DomainErrors::single(format!(
                            "unexpected closing XML element </{}>",
                            String::from_utf8_lossy(end.name().as_ref())
                        )));
                    }
                },
                Event::DocType(_) => {
                    return Err(DomainErrors::single(
                        "XML DTD/ENTITY declarations are not allowed",
                    ));
                }
                Event::Eof => {
                    if current.is_some() {
                        return Err(DomainErrors::single(
                            "invalid XML: unclosed <pedido> element",
                        ));
                    }
                    if root_open {
                        return Err(DomainErrors::single(
                            "invalid XML: unclosed <pedidos> element",
                        ));
                    }
                    if !root_seen || !root_closed {
                        return Err(DomainErrors::single("XML root element must be <pedidos>"));
                    }
                    break;
                }
                Event::Text(_)
                | Event::CData(_)
                | Event::Comment(_)
                | Event::Decl(_)
                | Event::PI(_) => {}
            }
        }

        errors.sort_by_key(|error| error.row_number().as_i64());
        Ok(ParsedOrderFile {
            total_rows,
            success_rows,
            orders,
            errors,
        })
    }
}

fn contains_forbidden_declaration(text: &str) -> bool {
    let bytes = text.as_bytes();
    bytes
        .windows(b"<!doctype".len())
        .any(|window| window.eq_ignore_ascii_case(b"<!doctype"))
        || bytes
            .windows(b"<!entity".len())
            .any(|window| window.eq_ignore_ascii_case(b"<!entity"))
}

fn next_row_number(total_rows: &mut i64, max_rows: usize) -> DomainResult<RowNumber> {
    *total_rows += 1;
    let limit = i64::try_from(max_rows).unwrap_or(i64::MAX);
    if *total_rows > limit {
        return Err(row_limit_error(max_rows));
    }
    RowNumber::try_new(*total_rows)
}

fn decode_attributes(start: &BytesStart<'_>) -> DomainResult<Vec<(String, String)>> {
    let mut decoded = Vec::new();
    for attribute in start.attributes() {
        let attribute = attribute
            .map_err(|error| DomainErrors::single(format!("invalid XML attribute: {error}")))?;
        let key = String::from_utf8_lossy(attribute.key.as_ref()).into_owned();
        let value = attribute
            .unescape_value()
            .map_err(|error| DomainErrors::single(format!("invalid XML attribute: {error}")))?
            .into_owned();
        decoded.push((key, value));
    }
    Ok(decoded)
}

fn attribute<'a>(attributes: &'a [(String, String)], name: &str) -> &'a str {
    attributes
        .iter()
        .find(|(key, _)| key == name)
        .map(|(_, value)| value.as_str())
        .unwrap_or("")
}

fn create_draft(
    job_id: &JobId,
    row_number: RowNumber,
    attributes: &[(String, String)],
) -> XmlPedidoDraft {
    let raw = RawOrderFields {
        numero: attribute(attributes, "numero"),
        filial: attribute(attributes, "filial"),
        cliente: attribute(attributes, "cliente"),
        loja: attribute(attributes, "loja"),
        data_emissao: attribute(attributes, "data_emissao"),
        status: attribute(attributes, "status"),
    };
    let mut errors = Vec::new();
    let header = validate_order_header(job_id, row_number, &raw, &mut errors);
    XmlPedidoDraft {
        job_id: *job_id,
        row_number,
        header,
        items: Vec::new(),
        item_elements: 0,
        errors,
        in_itens: false,
        item_open: false,
    }
}

fn add_item(draft: &mut XmlPedidoDraft, attributes: &[(String, String)]) {
    draft.item_elements += 1;
    let raw = RawItemFields {
        produto: attribute(attributes, "produto"),
        descricao: attribute(attributes, "descricao"),
        quantidade: attribute(attributes, "quantidade"),
        preco_unitario: attribute(attributes, "preco_unitario"),
    };
    if let Some(item) =
        validate_order_item(&draft.job_id, draft.row_number, &raw, &mut draft.errors)
    {
        draft.items.push(item);
    }
}

fn finish_pedido(
    draft: XmlPedidoDraft,
    seen_orders: &mut HashSet<(String, String)>,
    orders: &mut Vec<BulkOrder>,
    errors: &mut Vec<BulkRowError>,
    success_rows: &mut i64,
) {
    let XmlPedidoDraft {
        job_id,
        row_number,
        header,
        items,
        item_elements,
        errors: mut row_errors,
        in_itens: _,
        item_open: _,
    } = draft;

    if item_elements == 0 {
        row_errors.push(BulkRowError::new(
            job_id,
            row_number,
            None,
            "order must have at least one item",
        ));
    }
    if let Some(header) = &header {
        let key = (
            header.order_number.as_str().to_string(),
            header.branch.as_str().to_string(),
        );
        if !seen_orders.insert(key) {
            row_errors.push(BulkRowError::new(
                job_id,
                row_number,
                None,
                "duplicate order numero and filial in file",
            ));
        }
    }

    let mut built = None;
    if row_errors.is_empty() {
        if let Some(header) = header {
            match BulkOrder::new(
                job_id,
                header.order_number,
                header.branch,
                header.customer_code,
                header.store_code,
                header.issue_date,
                header.order_status,
                items,
            ) {
                Ok(order) => built = Some(order),
                Err(domain_errors) => {
                    for error in domain_errors.iter() {
                        row_errors.push(BulkRowError::new(
                            job_id,
                            row_number,
                            None,
                            error.message(),
                        ));
                    }
                }
            }
        } else {
            row_errors.push(BulkRowError::new(
                job_id,
                row_number,
                None,
                "invalid order header",
            ));
        }
    }

    if let Some(order) = built {
        *success_rows += 1;
        orders.push(order);
    } else {
        errors.extend(row_errors);
    }
}

fn unexpected_element(element: &BytesStart<'_>) -> DomainErrors {
    DomainErrors::single(format!(
        "unexpected XML element <{}>",
        String::from_utf8_lossy(element.name().as_ref())
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rust_decimal::Decimal;

    fn parse(content: &str, max_rows: usize) -> DomainResult<ParsedOrderFile> {
        XmlOrderParser.parse(&JobId::new_v4(), content.as_bytes(), max_rows)
    }

    fn pedido(numero: &str, filial: &str) -> String {
        format!(
            r#"<pedido numero="{numero}" filial="{filial}" cliente="0001" loja="01" data_emissao="2026-12-01" status="Aprovado"><itens><item produto="PA1" descricao="Plano" quantidade="2" preco_unitario="10.50"/><item produto="PA2" descricao="Suporte" quantidade="1" preco_unitario="4"/></itens></pedido>"#
        )
    }

    #[test]
    fn parser_exposes_xml_format() {
        assert_eq!(XmlOrderParser.format(), FileFormat::Xml);
    }

    #[test]
    fn valid_xml_builds_order_with_items_and_unecapes_attributes() {
        let xml = r#"<?xml version="1.0"?><pedidos><pedido numero="C0001" filial="01" cliente="0001" loja="01" data_emissao="2026-12-01" status="Aprovado"><itens><item produto="PA1" descricao="Plano &amp; Suporte" quantidade="2" preco_unitario="10.50"/><item produto="PA2" descricao="Suporte" quantidade="1" preco_unitario="4"/></itens></pedido></pedidos>"#;
        let parsed = parse(xml, 10).unwrap();
        assert_eq!(parsed.total_rows, 1);
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(parsed.error_rows(), 0);
        assert_eq!(parsed.orders.len(), 1);
        let order = &parsed.orders[0];
        assert_eq!(order.items().len(), 2);
        assert_eq!(order.items()[0].description().as_str(), "Plano & Suporte");
        assert_eq!(order.total_value().as_decimal(), Decimal::new(2500, 2));
    }

    #[test]
    fn accepts_self_closing_root_and_non_self_closing_item_from_cache() {
        // Regressão de documentação: itens podem usar tag com fechamento explícito.
        let xml = r#"<pedidos><pedido numero="C1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01" status="A"><itens><item produto="P" descricao="D" quantidade="1" preco_unitario="2"></item></itens></pedido></pedidos>"#;
        let parsed = parse(xml, 10).unwrap();
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(parsed.orders[0].items().len(), 1);

        let empty = parse("<pedidos/>", 10).unwrap();
        assert_eq!(empty.total_rows, 0);
        assert_eq!(empty.success_rows, 0);
    }

    #[test]
    fn malformed_order_accumulates_errors_for_header_and_all_items() {
        let xml = r#"
        <pedidos>
          <pedido numero="" filial="01" cliente="C" loja="01" data_emissao="2026-13-01" status="A">
            <itens>
              <item produto="" descricao="D" quantidade="0" preco_unitario="-1"/>
            </itens>
          </pedido>
        </pedidos>
        "#;
        let parsed = parse(xml, 10).unwrap();
        assert_eq!(parsed.total_rows, 1);
        assert_eq!(parsed.success_rows, 0);
        assert_eq!(parsed.error_rows(), 1);
        assert!(parsed.orders.is_empty());
        let fields: Vec<_> = parsed.errors.iter().filter_map(|e| e.field()).collect();
        assert_eq!(
            fields,
            vec![
                "numero",
                "data_emissao",
                "produto",
                "quantidade",
                "preco_unitario"
            ]
        );
        assert!(parsed
            .errors
            .iter()
            .all(|error| error.row_number().as_i64() == 1));
    }

    #[test]
    fn missing_attributes_and_items_are_reported() {
        let xml = r#"<pedidos><pedido numero="C1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01"><itens/></pedido></pedidos>"#;
        let parsed = parse(xml, 10).unwrap();
        assert_eq!(parsed.error_rows(), 1);
        let fields: Vec<_> = parsed.errors.iter().filter_map(|e| e.field()).collect();
        assert_eq!(fields, vec!["status"]);
        assert!(parsed
            .errors
            .iter()
            .any(|error| error.message() == "order must have at least one item"));

        let self_closing = r#"<pedidos><pedido numero="C1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01" status="A"/></pedidos>"#;
        let parsed = parse(self_closing, 10).unwrap();
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(
            parsed.errors[0].message(),
            "order must have at least one item"
        );
    }

    #[test]
    fn duplicate_numero_filial_marks_exceeding_occurrence_as_error() {
        let xml = format!(
            "<pedidos>{}{}</pedidos>",
            pedido("C1", "01"),
            pedido("C1", "01")
        );
        let parsed = parse(&xml, 10).unwrap();
        assert_eq!(parsed.total_rows, 2);
        assert_eq!(parsed.success_rows, 1);
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.orders.len(), 1);
        assert_eq!(parsed.orders[0].items().len(), 2);
        assert_eq!(parsed.errors.len(), 1);
        assert_eq!(parsed.errors[0].row_number().as_i64(), 2);
        assert_eq!(
            parsed.errors[0].message(),
            "duplicate order numero and filial in file"
        );

        let different_branch = format!(
            "<pedidos>{}{}</pedidos>",
            pedido("C1", "01"),
            pedido("C1", "02")
        );
        let parsed = parse(&different_branch, 10).unwrap();
        assert_eq!(parsed.success_rows, 2);
        assert!(parsed.errors.is_empty());
    }

    #[test]
    fn row_number_uses_pedido_index_not_physical_line() {
        let xml = "<pedidos>\n\n  <pedido numero=\"1\" filial=\"01\" cliente=\"C\" loja=\"01\" data_emissao=\"bad\" status=\"A\"><itens><item produto=\"P\" descricao=\"D\" quantidade=\"1\" preco_unitario=\"1\"/></itens></pedido>\n\n  <pedido numero=\"2\" filial=\"01\" cliente=\"C\" loja=\"01\" data_emissao=\"bad\" status=\"A\"><itens><item produto=\"P\" descricao=\"D\" quantidade=\"1\" preco_unitario=\"1\"/></itens></pedido>\n</pedidos>";
        let parsed = parse(xml, 10).unwrap();
        assert_eq!(parsed.total_rows, 2);
        assert_eq!(parsed.success_rows, 0);
        let rows: Vec<_> = parsed
            .errors
            .iter()
            .map(|e| e.row_number().as_i64())
            .collect();
        assert_eq!(rows, vec![1, 2]);
    }

    #[test]
    fn enforces_max_rows_and_accepts_exact_limit() {
        let one = format!("<pedidos>{}</pedidos>", pedido("C1", "01"));
        let two = format!(
            "<pedidos>{}{}</pedidos>",
            pedido("C1", "01"),
            pedido("C2", "01")
        );
        assert!(parse(&one, 1).is_ok());
        let err = parse(&two, 1).unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "row limit exceeded: maximum is 1"
        );
    }

    #[test]
    fn rejects_empty_non_utf8_dtd_entity_and_malformed_xml() {
        assert_eq!(
            parse("  ", 10).unwrap_err().as_slice()[0].message(),
            "XML file is empty"
        );
        let err = XmlOrderParser
            .parse(&JobId::new_v4(), &[0xff], 10)
            .unwrap_err();
        assert_eq!(
            err.as_slice()[0].message(),
            "XML file content must be UTF-8"
        );

        let dtd = r#"<!DOCTYPE pedidos [<!ENTITY xxe SYSTEM "file:///etc/passwd">]><pedidos/>"#;
        assert!(parse(dtd, 10).unwrap_err().as_slice()[0]
            .message()
            .contains("DTD/ENTITY"));
        let entity = r#"<!entity foo "bar"><pedidos/>"#;
        assert!(parse(entity, 10).is_err());

        assert!(parse("<pedidos><pedido></pedidos>", 10).is_err());
        assert!(parse("<pedidos>", 10).is_err());
        assert!(parse("<outro/>", 10).is_err());
        assert!(parse("plain text", 10).is_err());
        assert!(parse("<pedidos><itens/></pedidos>", 10).is_err());
        assert!(parse(
            r#"<pedidos><pedido numero="1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01" status="A"><itens><item produto="P" descricao="D" quantidade="1" preco_unitario="1"/></itens></pedido><pedidos/>"#,
            10
        )
        .is_err());
    }

    #[test]
    fn rejects_unexpected_category_and_item_placement() {
        assert!(parse("<pedidos><categoria/></pedidos>", 10).is_err());
        assert!(parse(
            r#"<pedidos><pedido numero="1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01" status="A"><item produto="P" descricao="D" quantidade="1" preco_unitario="1"/></pedido></pedidos>"#,
            10
        )
        .is_err());
        assert!(parse("<pedidos></pedidos></pedidos>", 10).is_err());
    }

    #[test]
    fn xml_order_total_overflow_becomes_row_error() {
        let huge = "79228162514264337593543950335";
        let xml = format!(
            r#"<pedidos><pedido numero="C1" filial="01" cliente="C" loja="01" data_emissao="2026-12-01" status="A"><itens><item produto="P" descricao="D" quantidade="{huge}" preco_unitario="2"/></itens></pedido></pedidos>"#
        );
        let parsed = parse(&xml, 10).unwrap();
        assert_eq!(parsed.success_rows, 0);
        assert_eq!(parsed.error_rows(), 1);
        assert_eq!(parsed.errors[0].message(), "order total overflow");
    }
}
