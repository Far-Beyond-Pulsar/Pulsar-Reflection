//! i32 primitive type implementation

use crate::pulsar_type;

// M3-alpha Task 2 (audit follow-up): see bool.rs — `editor` is GPUI-typed and
// only present behind `prims-gpui`.
#[cfg_attr(
    feature = "prims-gpui",
    pulsar_type(
        serialize_json_with = serialize_i32_json,
        deserialize_json_with = deserialize_i32_json,
        editor = super::number::number_editor::<i32>
    )
)]
#[cfg_attr(
    not(feature = "prims-gpui"),
    pulsar_type(
        serialize_json_with = serialize_i32_json,
        deserialize_json_with = deserialize_i32_json
    )
)]
type RegisteredI32 = i32;

#[crate::pulsar_conversion(id = "numeric.i32_to_i64")]
fn convert_i32_to_i64(value: i32) -> i64 {
    i64::from(value)
}

#[crate::pulsar_conversion]
fn convert_i32_to_u32(value: i32) -> Result<u32, String> {
    u32::try_from(value).map_err(|_| "integer value is outside the target type's range".to_string())
}

#[crate::pulsar_conversion]
fn convert_i32_to_u64(value: i32) -> Result<u64, String> {
    u64::try_from(value).map_err(|_| "integer value is outside the target type's range".to_string())
}

#[crate::pulsar_conversion]
fn convert_i32_to_f32(value: i32) -> f32 {
    value as f32
}

#[crate::pulsar_conversion]
fn convert_i32_to_f64(value: i32) -> f64 {
    value as f64
}

#[crate::pulsar_conversion]
fn convert_i32_to_string(value: i32) -> String {
    value.to_string()
}

fn serialize_i32_json(value: &i32) -> crate::ReflectResult<serde_json::Value> {
    Ok(serde_json::json!(*value))
}

fn deserialize_i32_json(value: serde_json::Value) -> crate::ReflectResult<i32> {
    // A value that does not fit is a mismatch, never a truncation.
    value
        .as_i64()
        .and_then(|v| i32::try_from(v).ok())
        .ok_or_else(|| crate::ReflectError::TypeMismatch {
            expected: "i32",
            found: format!("{:?}", value),
        })
}

#[cfg(test)]
mod tests {
    use crate::{JsonDeserializer, JsonSerializer, Reflectable, RUNTIME_TYPE_REGISTRY};

    #[test]
    fn test_i32_registered() {
        let info = RUNTIME_TYPE_REGISTRY.get::<i32>().unwrap();
        assert_eq!(info.type_name, "i32");
        assert_eq!(info.size, 4);
        assert_eq!(info.align, 4);
    }

    #[test]
    fn test_i32_serialization() {
        let value: i32 = -12345;
        let mut serializer = JsonSerializer::new();
        value.serialize(&mut serializer).unwrap();

        let json = serializer.as_json();
        assert_eq!(json.as_i64().unwrap(), value as i64);
    }

    #[test]
    fn test_i32_deserialization() {
        let json = serde_json::json!(42);
        let mut deserializer = JsonDeserializer::new(json);
        let value = i32::deserialize(&mut deserializer).unwrap();
        assert_eq!(value, 42);
    }

    #[test]
    fn a_number_that_does_not_fit_i32_is_rejected() {
        for json in [
            serde_json::json!(i64::from(i32::MAX) + 1),
            serde_json::json!(i64::from(i32::MIN) - 1),
        ] {
            let mut deserializer = JsonDeserializer::new(json.clone());
            assert!(i32::deserialize(&mut deserializer).is_err(), "{json}");
        }
    }

    #[test]
    fn test_i32_clone_any() {
        let value: i32 = -999;
        let boxed = value.clone_any();
        assert_eq!(*boxed.downcast::<i32>().unwrap(), -999);
    }
}
