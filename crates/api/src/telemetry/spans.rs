//! Convenções de spans de negócio (EP-105).

use opentelemetry::trace::Status as OtelStatus;
use tracing::Span;
use tracing_opentelemetry::OpenTelemetrySpanExt;

/// Marca o span como erro (`error=true` + evento + status OTel de erro).
///
/// Campos `error` não declarados no span são ignorados pelo subscriber;
/// o evento de erro e o status OTel continuam sendo registrados.
pub fn record_error(span: &Span, reason: impl AsRef<str>) {
    let reason = reason.as_ref();
    span.record("error", true);
    span.in_scope(|| {
        tracing::error!(error = true, reason, "operation failed");
    });
    span.set_status(OtelStatus::error(reason.to_string()));
}

#[cfg(test)]
pub(crate) mod test_support {
    use std::cell::RefCell;
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex, Once};

    #[derive(Clone, Default)]
    pub(crate) struct SharedBuffer {
        data: Arc<Mutex<Vec<u8>>>,
    }

    impl SharedBuffer {
        pub(crate) fn contents(&self) -> String {
            String::from_utf8_lossy(&self.data.lock().expect("buffer lock")).into_owned()
        }

        fn append(&self, bytes: &[u8]) {
            self.data
                .lock()
                .expect("buffer lock")
                .extend_from_slice(bytes);
        }
    }

    thread_local! {
        static ACTIVE_BUFFER: RefCell<Option<SharedBuffer>> = const { RefCell::new(None) };
    }

    pub(crate) struct CaptureGuard {
        previous: Option<SharedBuffer>,
    }

    impl Drop for CaptureGuard {
        fn drop(&mut self) {
            ACTIVE_BUFFER.with(|slot| {
                *slot.borrow_mut() = self.previous.take();
            });
        }
    }

    struct DynamicWriter;

    impl Write for DynamicWriter {
        fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
            ACTIVE_BUFFER.with(|slot| {
                if let Some(buffer) = slot.borrow().as_ref() {
                    buffer.append(buf);
                }
            });
            Ok(buf.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    static INIT: Once = Once::new();

    fn install_global_subscriber() {
        INIT.call_once(|| {
            let subscriber = tracing_subscriber::fmt()
                .with_writer(|| DynamicWriter)
                .with_ansi(false)
                .with_max_level(tracing::Level::TRACE)
                .json()
                .with_current_span(true)
                .with_span_list(true)
                .finish();
            let _ = tracing::subscriber::set_global_default(subscriber);
        });
    }

    pub(crate) fn capture_logs() -> (SharedBuffer, CaptureGuard) {
        install_global_subscriber();
        let buffer = SharedBuffer::default();
        let previous = ACTIVE_BUFFER.with(|slot| slot.replace(Some(buffer.clone())));
        (buffer, CaptureGuard { previous })
    }
}

#[cfg(test)]
mod tests {
    use super::test_support::capture_logs;
    use super::*;

    #[test]
    fn record_error_marks_span_and_emits_error_event() {
        let (buffer, guard) = capture_logs();

        let span = tracing::info_span!(
            "business_span",
            operation = "test",
            error = tracing::field::Empty
        );
        record_error(&span, "boom reason");
        drop(guard);

        let captured = buffer.contents();
        let lines: Vec<serde_json::Value> = captured
            .lines()
            .filter(|line| !line.trim().is_empty())
            .map(|line| serde_json::from_str(line).expect("json log"))
            .collect();
        let event = lines
            .iter()
            .find(|line| line["fields"]["message"] == "operation failed")
            .unwrap_or_else(|| panic!("missing error event: {captured}"));
        assert_eq!(event["fields"]["error"], true);
        assert_eq!(event["fields"]["reason"], "boom reason");
        assert_eq!(event["span"]["operation"], "test");
        assert_eq!(event["span"]["error"], true);
    }

    #[test]
    fn record_error_ignores_undeclared_error_field_without_panicking() {
        let span = tracing::info_span!("plain_span");
        record_error(&span, "still works");
    }
}
