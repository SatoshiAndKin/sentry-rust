use sentry_core::protocol::{SpanId, SpanStatus, TraceId, Value};

pub(crate) fn convert_span_id(span_id: &opentelemetry::SpanId) -> SpanId {
    span_id.to_bytes().into()
}

pub(crate) fn convert_trace_id(trace_id: &opentelemetry::TraceId) -> TraceId {
    trace_id.to_bytes().into()
}

pub(crate) fn convert_span_status(status: &opentelemetry::trace::Status) -> SpanStatus {
    match status {
        opentelemetry::trace::Status::Unset | opentelemetry::trace::Status::Ok => SpanStatus::Ok,
        opentelemetry::trace::Status::Error { description } => {
            description.parse().unwrap_or(SpanStatus::UnknownError)
        }
    }
}

pub(crate) fn convert_span_kind(kind: opentelemetry::trace::SpanKind) -> Value {
    Value::from(format!("{kind:?}").to_lowercase().as_str())
}

pub(crate) fn convert_value(value: opentelemetry::Value) -> Value {
    match value {
        opentelemetry::Value::Bool(value) => Value::from(value),
        opentelemetry::Value::I64(value) => Value::from(value),
        opentelemetry::Value::F64(value) => Value::new_f64(value).unwrap_or_default(),
        opentelemetry::Value::String(value) => Value::from(value.as_str()),
        opentelemetry::Value::Array(array) => match array {
            opentelemetry::Array::Bool(items) => items.into_iter().collect(),
            opentelemetry::Array::I64(items) => items.into_iter().collect(),
            opentelemetry::Array::F64(items) => {
                items.into_iter().filter_map(Value::new_f64).collect()
            }
            opentelemetry::Array::String(items) => {
                items.iter().map(|value| value.as_str()).collect()
            }
            _ => Value::default(),
        },
        _ => Value::default(),
    }
}
