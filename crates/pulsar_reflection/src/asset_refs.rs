//! Shared reflected asset-reference value types.

use serde::{Deserialize, Serialize};
use std::marker::PhantomData;

/// A category used to prevent assigning a reference to the wrong asset kind.
pub trait AssetKind: 'static {
    const KIND: &'static str;
    /// File extensions accepted by this reference kind, without leading dots.
    /// The picker uses this list to avoid returning a GUID belonging to a
    /// different asset category.
    const EXTENSIONS: &'static [&'static str] = &[];

    fn accepts_path(path: &std::path::Path) -> bool {
        let Some(extension) = path.extension().and_then(|extension| extension.to_str()) else {
            return false;
        };
        Self::EXTENSIONS
            .iter()
            .any(|candidate| candidate.eq_ignore_ascii_case(extension))
    }
}

/// Says which [`AssetKind`] a reflected `AssetRef<K>` type is. Submitted by
/// the macro that reflects a kind's reference, so a kind that can be a
/// property is always listed (there is no second step to forget).
pub struct AssetRefKindHint {
    /// `TypeId` of `AssetRef<K>`.
    pub type_id: fn() -> std::any::TypeId,
    /// `K::KIND`.
    pub kind: &'static str,
}

inventory::collect!(AssetRefKindHint);

/// The asset kind a property of this type references, looking through
/// `Option` and `Vec` (so `Option<AssetRef<K>>` and `Vec<AssetRef<K>>` both
/// answer `K::KIND`). `None` for every other type.
///
/// This is what lets a host find the asset references of any component from
/// its reflected properties, without naming the component or the property.
pub fn asset_kind_of(info: &crate::RuntimeTypeInfo) -> Option<&'static str> {
    use crate::{TypeStructure, WrapperType};
    if let Some(hint) = crate::runtime::asset_ref_kinds()
        .iter()
        .find(|hint| (hint.type_id)() == info.type_id)
    {
        return Some(hint.kind);
    }
    match &info.structure {
        TypeStructure::Wrapper {
            wrapper_kind: WrapperType::Option | WrapperType::Vec,
            inner,
        } => asset_kind_of(inner),
        _ => None,
    }
}

/// A stable GUID reference whose kind is checked by Rust's type system.
///
/// The marker has no serialized representation; every `AssetRef<K>` is a
/// canonical UUID string on disk.
pub struct AssetRef<K: AssetKind> {
    id: String,
    marker: PhantomData<fn() -> K>,
}

impl<K: AssetKind> AssetRef<K> {
    pub fn new() -> Self {
        Self {
            id: uuid::Uuid::new_v4().to_string(),
            marker: PhantomData,
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        uuid::Uuid::parse_str(value.trim().trim_matches(|c| c == '{' || c == '}'))
            .ok()
            .map(|id| Self {
                id: id.to_string(),
                marker: PhantomData,
            })
    }

    pub fn as_str(&self) -> &str {
        &self.id
    }
}

impl<K: AssetKind> Clone for AssetRef<K> {
    fn clone(&self) -> Self {
        Self {
            id: self.id.clone(),
            marker: PhantomData,
        }
    }
}

impl<K: AssetKind> std::fmt::Debug for AssetRef<K> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("AssetRef").field(&self.id).finish()
    }
}

impl<K: AssetKind> PartialEq for AssetRef<K> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl<K: AssetKind> Eq for AssetRef<K> {}
impl<K: AssetKind> std::hash::Hash for AssetRef<K> {
    fn hash<H: std::hash::Hasher>(&self, state: &mut H) {
        std::hash::Hash::hash(&self.id, state);
    }
}
impl<K: AssetKind> Default for AssetRef<K> {
    fn default() -> Self {
        Self::new()
    }
}
impl<K: AssetKind> Serialize for AssetRef<K> {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.id)
    }
}
impl<'de, K: AssetKind> Deserialize<'de> for AssetRef<K> {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let value = String::deserialize(deserializer)?;
        Self::parse(&value)
            .ok_or_else(|| serde::de::Error::custom("asset reference must be a UUID"))
    }
}

pub enum TextureAssetKind {}
impl AssetKind for TextureAssetKind {
    const KIND: &'static str = "texture";
    const EXTENSIONS: &'static [&'static str] = &[
        "png", "jpg", "jpeg", "exr", "hdr", "tga", "webp", "bmp", "dds", "tif", "tiff", "pif",
    ];
}
pub enum MaterialAssetKind {}
impl AssetKind for MaterialAssetKind {
    const KIND: &'static str = "material";
    const EXTENSIONS: &'static [&'static str] = &["mat", "pulsarmat", "material"];
}
pub enum ImageAssetKind {}
impl AssetKind for ImageAssetKind {
    const KIND: &'static str = "image";
    const EXTENSIONS: &'static [&'static str] = &[
        "png", "jpg", "jpeg", "exr", "hdr", "tga", "webp", "bmp", "dds", "ktx", "gif", "tif",
        "tiff", "pif",
    ];
}
pub enum SkeletonAssetKind {}
impl AssetKind for SkeletonAssetKind {
    const KIND: &'static str = "skeleton";
    const EXTENSIONS: &'static [&'static str] = &["skeleton"];
}
pub enum SkeletalMeshAssetKind {}
impl AssetKind for SkeletalMeshAssetKind {
    const KIND: &'static str = "skmesh";
    const EXTENSIONS: &'static [&'static str] = &["skmesh"];
}
pub enum AnimationSequenceAssetKind {}
impl AssetKind for AnimationSequenceAssetKind {
    const KIND: &'static str = "animseq";
    const EXTENSIONS: &'static [&'static str] = &["animseq"];
}
pub enum BlendSpaceAssetKind {}
impl AssetKind for BlendSpaceAssetKind {
    const KIND: &'static str = "blendspace";
    const EXTENSIONS: &'static [&'static str] = &["blendspace"];
}
pub enum AnimationMontageAssetKind {}
impl AssetKind for AnimationMontageAssetKind {
    const KIND: &'static str = "anim_montage";
    const EXTENSIONS: &'static [&'static str] = &["montage"];
}
/// An input mapping (`.inputmap`): the bindings a player's input activates.
pub enum InputMapAssetKind {}
impl AssetKind for InputMapAssetKind {
    const KIND: &'static str = "inputmap";
    const EXTENSIONS: &'static [&'static str] = &["inputmap"];
}
/// An input action (`.inputaction`): what a mapping's keys produce.
pub enum InputActionAssetKind {}
impl AssetKind for InputActionAssetKind {
    const KIND: &'static str = "inputaction";
    const EXTENSIONS: &'static [&'static str] = &["inputaction"];
}
pub enum AnimationGraphAssetKind {}
impl AssetKind for AnimationGraphAssetKind {
    const KIND: &'static str = "anim_graph";
    const EXTENSIONS: &'static [&'static str] = &["animgraph"];
}
pub enum RetargetProfileAssetKind {}
impl AssetKind for RetargetProfileAssetKind {
    const KIND: &'static str = "anim_retarget";
    const EXTENSIONS: &'static [&'static str] = &["animretarget"];
}
pub enum IkRigAssetKind {}
impl AssetKind for IkRigAssetKind {
    const KIND: &'static str = "ik_rig";
    const EXTENSIONS: &'static [&'static str] = &["ikrig"];
}
pub enum IkRetargeterAssetKind {}
impl AssetKind for IkRetargeterAssetKind {
    const KIND: &'static str = "ik_retarget";
    const EXTENSIONS: &'static [&'static str] = &["ikretarget"];
}
pub enum PoseDatabaseAssetKind {}
impl AssetKind for PoseDatabaseAssetKind {
    const KIND: &'static str = "pose_db";
    const EXTENSIONS: &'static [&'static str] = &["posedb"];
}

pub type TextureRef = AssetRef<TextureAssetKind>;
pub type MaterialRef = AssetRef<MaterialAssetKind>;
pub type ImageRef = AssetRef<ImageAssetKind>;

/// A texture reference that reads legacy project paths and writes stable GUIDs.
///
/// Both representations remain JSON strings so existing shader graph data can
/// be loaded without migration errors. New picker selections use the GUID form.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TextureSrc {
    value: String,
    is_legacy_path: bool,
}

impl TextureSrc {
    /// Construct a compatibility reference from a project-relative path.
    pub fn new(path: impl Into<String>) -> Self {
        Self {
            value: path.into(),
            is_legacy_path: true,
        }
    }

    /// Construct a GUID-backed reference for a selected texture asset.
    pub fn from_ref(reference: TextureRef) -> Self {
        Self {
            value: reference.as_str().to_owned(),
            is_legacy_path: false,
        }
    }

    fn from_serialized(value: String) -> Self {
        let is_legacy_path = TextureRef::parse(&value).is_none();
        Self {
            value,
            is_legacy_path,
        }
    }

    pub fn as_str(&self) -> &str {
        &self.value
    }

    pub fn asset_ref(&self) -> Option<TextureRef> {
        (!self.is_legacy_path)
            .then(|| TextureRef::parse(&self.value))
            .flatten()
    }

    pub fn legacy_path(&self) -> Option<&str> {
        self.is_legacy_path.then_some(self.value.as_str())
    }

    pub fn is_empty(&self) -> bool {
        self.value.is_empty()
    }
}

impl From<String> for TextureSrc {
    fn from(path: String) -> Self {
        Self::new(path)
    }
}

impl From<&str> for TextureSrc {
    fn from(path: &str) -> Self {
        Self::new(path)
    }
}

impl std::fmt::Display for TextureSrc {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.value)
    }
}

impl Serialize for TextureSrc {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(&self.value)
    }
}

impl<'de> Deserialize<'de> for TextureSrc {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        String::deserialize(deserializer).map(Self::from_serialized)
    }
}

fn serialize_texture_src(value: &TextureSrc) -> crate::ReflectResult<serde_json::Value> {
    Ok(serde_json::Value::String(value.value.clone()))
}

fn deserialize_texture_src(value: serde_json::Value) -> crate::ReflectResult<TextureSrc> {
    value
        .as_str()
        .map(|value| TextureSrc::from_serialized(value.to_owned()))
        .ok_or_else(|| crate::ReflectError::TypeMismatch {
            expected: "TextureSrc",
            found: format!("{value:?}"),
        })
}

#[crate::pulsar_type(
    serialize_json_with = serialize_texture_src,
    deserialize_json_with = deserialize_texture_src
)]
#[allow(dead_code)]
type RegisteredTextureSrc = TextureSrc;


/// Registers a typed asset reference as a reflected value serialized as its
/// UUID string, so a component can expose `Option<AssetRef<K>>` as a property.
macro_rules! reflect_asset_ref {
    ($alias:ident, $kind:ty, $ser:ident, $de:ident) => {
        fn $ser(value: &AssetRef<$kind>) -> crate::ReflectResult<serde_json::Value> {
            Ok(serde_json::Value::String(value.as_str().to_owned()))
        }

        fn $de(value: serde_json::Value) -> crate::ReflectResult<AssetRef<$kind>> {
            value
                .as_str()
                .and_then(AssetRef::parse)
                .ok_or_else(|| crate::ReflectError::TypeMismatch {
                    expected: stringify!($kind),
                    found: format!("{value:?}"),
                })
        }

        #[crate::pulsar_type(
            serialize_json_with = $ser,
            deserialize_json_with = $de
        )]
        #[allow(dead_code)]
        type $alias = AssetRef<$kind>;

        ::inventory::submit! {
            crate::asset_refs::AssetRefKindHint {
                type_id: || std::any::TypeId::of::<AssetRef<$kind>>(),
                kind: <$kind as AssetKind>::KIND,
            }
        }
    };
}

reflect_asset_ref!(
    RegisteredSkeletalMeshRef,
    SkeletalMeshAssetKind,
    serialize_skeletal_mesh_ref,
    deserialize_skeletal_mesh_ref
);
reflect_asset_ref!(
    RegisteredAnimationGraphRef,
    AnimationGraphAssetKind,
    serialize_animation_graph_ref,
    deserialize_animation_graph_ref
);
reflect_asset_ref!(
    RegisteredInputMapRef,
    InputMapAssetKind,
    serialize_input_map_ref,
    deserialize_input_map_ref
);

/// The optional form components use for an unset slot: `null` or a UUID string.
macro_rules! reflect_optional_asset_ref {
    ($alias:ident, $kind:ty, $ser:ident, $de:ident) => {
        fn $ser(value: &Option<AssetRef<$kind>>) -> crate::ReflectResult<serde_json::Value> {
            Ok(match value {
                Some(reference) => serde_json::Value::String(reference.as_str().to_owned()),
                None => serde_json::Value::Null,
            })
        }

        fn $de(value: serde_json::Value) -> crate::ReflectResult<Option<AssetRef<$kind>>> {
            if value.is_null() {
                return Ok(None);
            }
            value
                .as_str()
                .and_then(AssetRef::parse)
                .map(Some)
                .ok_or_else(|| crate::ReflectError::TypeMismatch {
                    expected: concat!("Option<AssetRef<", stringify!($kind), ">>"),
                    found: format!("{value:?}"),
                })
        }

        ::inventory::submit! {
            crate::RuntimeTypeRegistration {
                type_info: <Option<AssetRef<$kind>> as crate::Reflectable>::type_info,
                serialize_json: |value| match value.downcast_ref::<Option<AssetRef<$kind>>>() {
                    Some(typed) => $ser(typed),
                    None => Err(crate::ReflectError::SerializationFailed(
                        concat!("expected Option<AssetRef<", stringify!($kind), ">>").into(),
                    )),
                },
                deserialize_json: |value| {
                    $de(value).map(|v| Box::new(v) as Box<dyn std::any::Any>)
                },
            }
        }
    };
}

reflect_optional_asset_ref!(
    RegisteredOptionalSkeletalMeshRef,
    SkeletalMeshAssetKind,
    serialize_optional_skeletal_mesh_ref,
    deserialize_optional_skeletal_mesh_ref
);
reflect_optional_asset_ref!(
    RegisteredOptionalAnimationGraphRef,
    AnimationGraphAssetKind,
    serialize_optional_animation_graph_ref,
    deserialize_optional_animation_graph_ref
);
reflect_optional_asset_ref!(
    RegisteredOptionalInputMapRef,
    InputMapAssetKind,
    serialize_optional_input_map_ref,
    deserialize_optional_input_map_ref
);

#[cfg(test)]
mod asset_kind_hint_tests {
    use super::*;
    use crate::Reflectable;

    #[test]
    fn a_texture_slot_offers_only_formats_the_engine_reads() {
        for read in ["tif", "tiff", "dds", "tga"] {
            assert!(TextureAssetKind::EXTENSIONS.contains(&read), "{read}");
        }
        assert!(!TextureAssetKind::EXTENSIONS.contains(&"ktx"));
    }

    #[test]
    fn a_reflected_reference_says_which_kind_it_is_through_its_wrappers() {
        let bare = <AssetRef<InputMapAssetKind> as Reflectable>::type_info();
        let optional = <Option<AssetRef<InputMapAssetKind>> as Reflectable>::type_info();
        let list = <Vec<AssetRef<AnimationGraphAssetKind>> as Reflectable>::type_info();
        assert_eq!(asset_kind_of(bare), Some("inputmap"));
        assert_eq!(asset_kind_of(optional), Some("inputmap"));
        assert_eq!(asset_kind_of(list), Some("anim_graph"));
        assert_eq!(asset_kind_of(<String as Reflectable>::type_info()), None);
        assert_eq!(
            asset_kind_of(<Option<i32> as Reflectable>::type_info()),
            None
        );
    }
}
#[cfg(test)]
mod animation_kind_tests {
    use super::*;
    use std::collections::HashSet;
    use std::path::Path;

    #[test]
    fn animation_kinds_have_one_unique_extension_each() {
        let kinds: [(&str, &[&str]); 10] = [
            (SkeletonAssetKind::KIND, SkeletonAssetKind::EXTENSIONS),
            (SkeletalMeshAssetKind::KIND, SkeletalMeshAssetKind::EXTENSIONS),
            (AnimationSequenceAssetKind::KIND, AnimationSequenceAssetKind::EXTENSIONS),
            (BlendSpaceAssetKind::KIND, BlendSpaceAssetKind::EXTENSIONS),
            (AnimationMontageAssetKind::KIND, AnimationMontageAssetKind::EXTENSIONS),
            (AnimationGraphAssetKind::KIND, AnimationGraphAssetKind::EXTENSIONS),
            (RetargetProfileAssetKind::KIND, RetargetProfileAssetKind::EXTENSIONS),
            (IkRigAssetKind::KIND, IkRigAssetKind::EXTENSIONS),
            (IkRetargeterAssetKind::KIND, IkRetargeterAssetKind::EXTENSIONS),
            (PoseDatabaseAssetKind::KIND, PoseDatabaseAssetKind::EXTENSIONS),
        ];
        let mut seen_kinds = HashSet::new();
        let mut seen_extensions = HashSet::new();
        for (kind, extensions) in kinds {
            assert!(seen_kinds.insert(kind), "duplicate kind {kind}");
            assert_eq!(extensions.len(), 1, "{kind} must have exactly one extension");
            assert!(seen_extensions.insert(extensions[0]), "shared extension");
        }
    }

    #[test]
    fn kinds_only_accept_their_own_extension() {
        assert!(AnimationMontageAssetKind::accepts_path(Path::new("a/b.montage")));
        assert!(!AnimationMontageAssetKind::accepts_path(Path::new("a/b.anim_montage")));
        assert!(!AnimationMontageAssetKind::accepts_path(Path::new("a/b.animmontage")));
        assert!(!AnimationGraphAssetKind::accepts_path(Path::new("a/b.anim_graph")));
        assert!(IkRigAssetKind::accepts_path(Path::new("rig.IKRIG")));
        assert!(!IkRigAssetKind::accepts_path(Path::new("rig.ikretarget")));
        assert!(PoseDatabaseAssetKind::accepts_path(Path::new("x.posedb")));
    }

    #[test]
    fn typed_refs_round_trip_as_plain_uuid_strings() {
        let reference = IkRetargeterAssetKind::default_ref();
        let text = serde_json::to_string(&reference).unwrap();
        let back: AssetRef<IkRetargeterAssetKind> = serde_json::from_str(&text).unwrap();
        assert_eq!(reference, back);
        assert!(serde_json::from_str::<AssetRef<IkRigAssetKind>>("\"not-a-uuid\"").is_err());
    }

    impl IkRetargeterAssetKind {
        fn default_ref() -> AssetRef<Self> {
            AssetRef::new()
        }
    }
}

/// A property that opted out of raising events (`#[property(events = false)]`):
/// an asset reference that names an asset but whose events scripts should not
/// be offered through the component. Submitted by `#[engine_class]`.
pub struct PropertyEventsOptOut {
    pub class_name: &'static str,
    pub property: &'static str,
}

inventory::collect!(PropertyEventsOptOut);

/// Whether the asset events of `class_name.property` are offered (the default;
/// `false` after `#[property(events = false)]`).
pub fn property_declares_events(class_name: &str, property: &str) -> bool {
    !crate::runtime::events_opt_outs()
        .iter()
        .any(|opt_out| opt_out.class_name == class_name && opt_out.property == property)
}
