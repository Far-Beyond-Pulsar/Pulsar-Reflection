//! Values within values: every kind of container, in each other and in structs, read and
//! written through the registry as properties are.

use pulsar_reflection::serde_json::{json, Value};
use pulsar_reflection::{ReflectError, Reflectable, TypeStructure, WrapperType, RUNTIME_TYPE_REGISTRY};
use std::any::Any;
use std::collections::{BTreeMap, HashMap};
use std::fmt::Debug;

#[derive(Clone, Copy, Debug, Default, PartialEq, Reflectable)]
pub enum NestedSide {
    #[default]
    Left,
    Right,
}

#[derive(Clone, Debug, Default, PartialEq, Reflectable)]
pub struct NestedItem {
    pub name: String,
    pub side: NestedSide,
    pub at: [f32; 2],
}

#[derive(Clone, Debug, Default, PartialEq, Reflectable)]
pub struct NestedBag {
    pub best: Option<NestedItem>,
    pub items: Vec<NestedItem>,
    pub rows: Vec<Vec<i32>>,
    pub sides: Option<Vec<NestedSide>>,
    pub prices: HashMap<String, f32>,
    pub shelves: BTreeMap<String, Vec<Option<NestedItem>>>,
}

/// One nobody made reflected: it writes itself, with [`Metres`]' own name for its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Metres(f32);

#[derive(Clone, Debug, PartialEq, Reflectable)]
pub struct NestedCustom {
    pub lengths: Vec<Metres>,
}

fn metres_info() -> &'static pulsar_reflection::RuntimeTypeInfo {
    static INFO: std::sync::LazyLock<pulsar_reflection::RuntimeTypeInfo> =
        std::sync::LazyLock::new(|| pulsar_reflection::RuntimeTypeInfo {
            type_id: std::any::TypeId::of::<Metres>(),
            type_name: "Metres",
            size: size_of::<Metres>(),
            align: align_of::<Metres>(),
            structure: TypeStructure::Primitive,
            color: None,
        });
    &INFO
}

impl Reflectable for Metres {
    fn type_info() -> &'static pulsar_reflection::RuntimeTypeInfo {
        metres_info()
    }
    fn serialize(
        &self,
        serializer: &mut dyn pulsar_reflection::TypeSerializer,
    ) -> pulsar_reflection::ReflectResult<()> {
        serializer.serialize_registered(self)
    }
    fn deserialize(
        deserializer: &mut dyn pulsar_reflection::TypeDeserializer,
    ) -> pulsar_reflection::ReflectResult<Self> {
        let value = deserializer.deserialize_registered(metres_info())?;
        Ok(*value.downcast::<Self>().unwrap())
    }
    fn clone_any(&self) -> Box<dyn Any> {
        Box::new(self.clone())
    }
}

pulsar_reflection::inventory::submit! {
    pulsar_reflection::RuntimeTypeRegistration {
        type_info: metres_info,
        serialize_json: |value| {
            Ok(json!(format!("{} m", value.downcast_ref::<Metres>().unwrap().0)))
        },
        deserialize_json: |value| {
            let number = value.as_str().and_then(|text| text.strip_suffix(" m")?.parse().ok());
            number.map(|number| Box::new(Metres(number)) as Box<dyn Any>).ok_or_else(|| {
                ReflectError::DeserializationFailed(format!("not a length: {value}"))
            })
        },
    }
}

fn read<T: Reflectable>(json: Value) -> Result<T, ReflectError> {
    let made = RUNTIME_TYPE_REGISTRY.deserialize_json_for_type(T::type_info(), json)?;
    Ok(*made.downcast::<T>().expect("the type that was asked for"))
}

/// Writes `value`, expects `json`, and reads it back.
fn both_ways<T: Reflectable + PartialEq + Debug>(value: T, json: Value) {
    let info = T::type_info();
    let written = RUNTIME_TYPE_REGISTRY.serialize_json_for_any(&value).unwrap();
    assert_eq!(written, json, "{}", info.type_name);
    assert_eq!(read::<T>(written).unwrap(), value);
}

fn item(name: &str, side: NestedSide) -> NestedItem {
    NestedItem { name: name.into(), side, at: [1.0, -2.5] }
}

#[test]
fn a_struct_of_every_container_keeps_its_values() {
    let sword = item("sword", NestedSide::Right);
    let written = json!({ "name": "sword", "side": 1, "at": [1.0, -2.5] });
    let some = json!({ "has_value": true, "value": written });
    both_ways(
        NestedBag {
            best: Some(sword.clone()),
            items: vec![sword.clone(), NestedItem::default()],
            rows: vec![vec![1, 2], vec![], vec![-3]],
            sides: Some(vec![NestedSide::Right, NestedSide::Left]),
            prices: [("b", 2.5), ("a", 1.0)].map(|(key, price)| (key.to_owned(), price)).into(),
            shelves: BTreeMap::from([
                ("top".to_owned(), vec![Some(sword), None]),
                ("".to_owned(), vec![]),
            ]),
        },
        json!({
            "best": some,
            "items": [written, { "name": "", "side": 0, "at": [0.0, 0.0] }],
            "rows": [[1, 2], [], [-3]],
            "sides": { "has_value": true, "value": [1, 0] },
            "prices": { "a": 1.0, "b": 2.5 },
            "shelves": { "": [], "top": [some, { "has_value": false }] },
        }),
    );
    let none = json!({ "has_value": false });
    both_ways(
        NestedBag::default(),
        json!({ "best": none, "items": [], "rows": [], "sides": none, "prices": {}, "shelves": {} }),
    );
}

#[test]
fn containers_of_containers_need_no_registration() {
    both_ways(vec![Some(vec![1i32]), None], json!([
        { "has_value": true, "value": [1] },
        { "has_value": false },
    ]));
    // Nothing within nothing is not the same as nothing.
    both_ways(Some(None::<f32>), json!({ "has_value": true, "value": { "has_value": false } }));
    both_ways(None::<Option<f32>>, json!({ "has_value": false }));
    both_ways(
        HashMap::from([("a".to_owned(), HashMap::from([("b".to_owned(), true)]))]),
        json!({ "a": { "b": true } }),
    );
}

#[test]
fn a_type_with_its_own_codec_keeps_it_within_others() {
    both_ways(
        NestedCustom { lengths: vec![Metres(1.5), Metres(-2.0)] },
        json!({ "lengths": ["1.5 m", "-2 m"] }),
    );
    let error = read::<NestedCustom>(json!({ "lengths": ["1.5 m", "far"] })).unwrap_err();
    assert!(error.to_string().contains("not a length"), "{error}");
}

#[test]
fn type_information_goes_all_the_way_down() {
    let fields = NestedBag::type_info().fields().unwrap();
    let field = |name| fields.iter().find(|field| field.name == name).unwrap().type_info;
    let within = |info: &'static pulsar_reflection::RuntimeTypeInfo| match info.structure {
        TypeStructure::Wrapper { wrapper_kind, inner } => (wrapper_kind, inner),
        _ => panic!("{} is no container", info.type_name),
    };
    let (kind, shelf) = within(field("shelves"));
    assert_eq!(kind, WrapperType::HashMap, "a map, whichever keeps it");
    let (kind, place) = within(shelf);
    assert_eq!(kind, WrapperType::Vec);
    let (kind, thing) = within(place);
    assert_eq!((kind, thing.type_id), (WrapperType::Option, NestedItem::type_info().type_id));
    let side = thing.fields().unwrap().iter().find(|field| field.name == "side").unwrap();
    assert_eq!(side.type_info.enum_variants(), Some(&["Left", "Right"][..]));

    for info in [field("shelves"), shelf, place, thing] {
        assert!(RUNTIME_TYPE_REGISTRY.has_type_id(info.type_id), "{}", info.type_name);
        assert_eq!(RUNTIME_TYPE_REGISTRY.get_by_id(info.type_id).unwrap().type_id, info.type_id);
    }
}

#[test]
fn what_does_not_fit_is_refused_however_deep_it_is() {
    let bag = |change: fn(&mut Value)| {
        let mut json = RUNTIME_TYPE_REGISTRY.serialize_json_for_any(&NestedBag::default()).unwrap();
        change(&mut json);
        read::<NestedBag>(json)
    };
    assert_eq!(bag(|_| {}).unwrap(), NestedBag::default());
    type Change = fn(&mut Value);
    let wrong: [(&str, Change); 7] = [
        ("a list for a map", |bag| bag["prices"] = json!([1.0])),
        ("text for a number", |bag| bag["prices"] = json!({ "a": "one" })),
        ("a number for a list", |bag| bag["rows"] = json!([[1], 2])),
        ("a value that is said to be there", |bag| bag["best"] = json!({ "has_value": true })),
        ("no such variant", |bag| bag["sides"] = json!({ "has_value": true, "value": [2] })),
        ("an array of another length", |bag| {
            bag["items"] = json!([{ "name": "", "side": 0, "at": [0.0] }]);
        }),
        ("a missing field", |bag| {
            bag["shelves"] = json!({ "top": [{ "has_value": true, "value": { "name": "" } }] });
        }),
    ];
    for (what, change) in wrong {
        assert!(bag(change).is_err(), "{what}");
    }
}
