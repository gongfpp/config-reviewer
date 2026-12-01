use serde_json::Value;

/// Validate a JSON document against a local JSON Schema.
/// External references are intentionally unavailable in the offline app.
#[cfg(test)]
pub fn validate_json(schema_text: &str, document_text: &str) -> Result<Vec<String>, String> {
    let validator = compile_schema(schema_text)?;
    validate_document(&validator, document_text)
}

pub fn validate_document(
    validator: &jsonschema::Validator,
    document_text: &str,
) -> Result<Vec<String>, String> {
    let document: Value =
        serde_json::from_str(document_text).map_err(|error| format!("JSON 格式错误：{error}"))?;

    Ok(validator
        .iter_errors(&document)
        .map(|error| {
            let path = error.instance_path().to_string();
            if path.is_empty() {
                error.to_string()
            } else {
                format!("{path}：{error}")
            }
        })
        .collect())
}

pub fn validate_schema(schema_text: &str) -> Result<(), String> {
    compile_schema(schema_text).map(|_| ())
}

pub fn compile_schema(schema_text: &str) -> Result<jsonschema::Validator, String> {
    let schema: Value = serde_json::from_str(schema_text)
        .map_err(|error| format!("Schema 不是合法 JSON：{error}"))?;
    jsonschema::meta::validate(&schema).map_err(|error| format!("JSON Schema 无效：{error}"))?;
    jsonschema::validator_for(&schema).map_err(|error| format!("无法加载 JSON Schema：{error}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_required_fields_and_types_locally() {
        let schema = r#"{
            "$schema":"https://json-schema.org/draft/2020-12/schema",
            "type":"object",
            "properties":{"port":{"type":"integer","minimum":1}},
            "required":["port"]
        }"#;
        assert!(validate_json(schema, r#"{"port":8080}"#)
            .unwrap()
            .is_empty());
        let issues = validate_json(schema, r#"{"port":"bad"}"#).unwrap();
        assert!(!issues.is_empty());
        assert!(issues.iter().any(|issue| issue.contains("/port")));
    }

    #[test]
    fn rejects_invalid_schema_and_document() {
        assert!(validate_json(r#"{"type":"made-up"}"#, "{}").is_err());
        assert!(validate_json(r#"{"type":"object"}"#, "{").is_err());
    }
}
