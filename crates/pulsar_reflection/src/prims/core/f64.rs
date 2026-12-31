//! f64 primitive type implementation

use crate::pulsar_type;

#[cfg_attr(
    feature = "prims-gpui",
    pulsar_type(
        serialize_json_with = serialize_f64_json,
        deserialize_json_with = deserialize_f64_json,
        editor = super::number::number_editor::<f64>
    )
)]
#[cfg_attr(
    not(feature = "prims-gpui"),
    pulsar_type(
        serialize_json_with = serialize_f64_json,
        deserialize_json_with = deserialize_f64_json
    )
)]
type RegisteredF64 = f64;

// Float-to-integer conversions reject non-finite/out-of-range inputs. Values
// with a fractional part follow Rust's cast semantics and truncate toward zero.
#[crate::pulsar_conversion]
fn convert_f64_to_i32(value: f64) -> Result<i32, String> {
    if !value.is_finite() || value < i32::MIN as f64 || value >= 2147483648.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as i32)
}

#[crate::pulsar_conversion]
fn convert_f64_to_i64(value: f64) -> Result<i64, String> {
    if !value.is_finite() || value < -9223372036854775808.0 || value >= 9223372036854775808.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as i64)
}

#[crate::pulsar_conversion]
fn convert_f64_to_u32(value: f64) -> Result<u32, String> {
    if !value.is_finite() || value < 0.0 || value >= 4294967296.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as u32)
}

#[crate::pulsar_conversion]
fn convert_f64_to_u64(value: f64) -> Result<u64, String> {
    if !value.is_finite() || value < 0.0 || value >= 18446744073709551616.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as u64)
}

#[crate::pulsar_conversion]
fn convert_f64_to_f32(value: f64) -> Result<f32, String> {
    if !value.is_finite() || value < -(f32::MAX as f64) || value > f32::MAX as f64 {
        return Err("value is non-finite or outside the f32 range".to_string());
    }
    Ok(value as f32)
}

#[crate::pulsar_conversion]
fn convert_f64_to_string(value: f64) -> String {
    value.to_string()
}

fn serialize_f64_json(value: &f64) -> crate::ReflectResult<serde_json::Value> {
    Ok(serde_json::json!(*value))
}

fn deserialize_f64_json(value: serde_json::Value) -> crate::ReflectResult<f64> {
    value
        .as_f64()
        .ok_or_else(|| crate::ReflectError::TypeMismatch {
            expected: "f64",
            found: format!("{:?}", value),
        })
}

#[cfg(test)]
mod tests {
    use crate::{JsonDeserializer, JsonSerializer, Reflectable, RUNTIME_TYPE_REGISTRY};

    #[test]
    fn test_f64_registered() {
        let info = RUNTIME_TYPE_REGISTRY.get::<f64>().unwrap();
        assert_eq!(info.type_name, "f64");
        assert_eq!(info.size, 8);
        assert_eq!(info.align, 8);
    }

    #[test]
    fn test_f64_serialization() {
        let value: f64 = std::f64::consts::PI;
        let mut serializer = JsonSerializer::new();
        value.serialize(&mut serializer).unwrap();

        let json = serializer.as_json();
        assert_eq!(json.as_f64().unwrap(), value);
    }

    #[test]
    fn test_f64_deserialization() {
        let expected = std::f64::consts::E;
        let json = serde_json::json!(expected);
        let mut deserializer = JsonDeserializer::new(json);
        let value = f64::deserialize(&mut deserializer).unwrap();
        assert!((value - expected).abs() < 0.00001);
    }

    #[test]
    fn test_f64_clone_any() {
        let value: f64 = 42.0;
        let boxed = value.clone_any();
        assert_eq!(*boxed.downcast::<f64>().unwrap(), 42.0);
    }
}
