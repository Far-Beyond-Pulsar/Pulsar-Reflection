//! f32 primitive type implementation

use crate::pulsar_type;

// M3-alpha Task 2 (audit follow-up): see bool.rs — `editor` is GPUI-typed and
// only present behind `prims-gpui`.
#[cfg_attr(
    feature = "prims-gpui",
    pulsar_type(
        serialize_json_with = serialize_f32_json,
        deserialize_json_with = deserialize_f32_json,
        editor = super::number::number_editor::<f32>
    )
)]
#[cfg_attr(
    not(feature = "prims-gpui"),
    pulsar_type(
        serialize_json_with = serialize_f32_json,
        deserialize_json_with = deserialize_f32_json
    )
)]
type RegisteredF32 = f32;

// Float-to-integer conversions reject non-finite/out-of-range inputs. Values
// with a fractional part follow Rust's cast semantics and truncate toward zero.
#[crate::pulsar_conversion]
fn convert_f32_to_i32(value: f32) -> Result<i32, String> {
    let value = f64::from(value);
    if !value.is_finite() || value < i32::MIN as f64 || value >= 2147483648.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as i32)
}

#[crate::pulsar_conversion]
fn convert_f32_to_i64(value: f32) -> Result<i64, String> {
    let value = f64::from(value);
    if !value.is_finite() || value < -9223372036854775808.0 || value >= 9223372036854775808.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as i64)
}

#[crate::pulsar_conversion]
fn convert_f32_to_u32(value: f32) -> Result<u32, String> {
    let value = f64::from(value);
    if !value.is_finite() || value < 0.0 || value >= 4294967296.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as u32)
}

#[crate::pulsar_conversion]
fn convert_f32_to_u64(value: f32) -> Result<u64, String> {
    let value = f64::from(value);
    if !value.is_finite() || value < 0.0 || value >= 18446744073709551616.0 {
        return Err(
            "floating-point value is non-finite or outside the target integer range".to_string(),
        );
    }
    Ok(value as u64)
}

#[crate::pulsar_conversion]
fn convert_f32_to_f64(value: f32) -> f64 {
    f64::from(value)
}

#[crate::pulsar_conversion]
fn convert_f32_to_string(value: f32) -> String {
    value.to_string()
}

fn serialize_f32_json(value: &f32) -> crate::ReflectResult<serde_json::Value> {
    Ok(serde_json::json!(*value))
}

fn deserialize_f32_json(value: serde_json::Value) -> crate::ReflectResult<f32> {
    value
        .as_f64()
        .map(|v| v as f32)
        .ok_or_else(|| crate::ReflectError::TypeMismatch {
            expected: "f32",
            found: format!("{:?}", value),
        })
}

#[cfg(test)]
mod tests {
    use crate::{JsonDeserializer, JsonSerializer, Reflectable, RUNTIME_TYPE_REGISTRY};

    #[test]
    fn test_f32_registered() {
        let info = RUNTIME_TYPE_REGISTRY.get::<f32>().unwrap();
        assert_eq!(info.type_name, "f32");
        assert_eq!(info.size, 4);
        assert_eq!(info.align, 4);
    }

    #[test]
    fn test_f32_serialization() {
        let value: f32 = std::f32::consts::PI;
        let mut serializer = JsonSerializer::new();
        value.serialize(&mut serializer).unwrap();

        let json = serializer.as_json();
        assert_eq!(json.as_f64().unwrap(), value as f64);
    }

    #[test]
    fn test_f32_deserialization() {
        let expected = std::f32::consts::E;
        let json = serde_json::json!(expected);
        let mut deserializer = JsonDeserializer::new(json);
        let value = f32::deserialize(&mut deserializer).unwrap();
        assert!((value - expected).abs() < 0.00001);
    }

    #[test]
    fn test_f32_clone_any() {
        let value: f32 = 42.0;
        let boxed = value.clone_any();
        assert_eq!(*boxed.downcast::<f32>().unwrap(), 42.0);
    }
}
