//! Core reflection system for Pulsar Engine
//!
//! Provides runtime type information for engine classes (components, actors, etc.)
//! similar to the property-reflection macros of C++ game engines. Enables automatic UI generation,
//! serialization, and runtime introspection.
//!
//! # Example
//!
//! ```ignore
//! use pulsar_reflection::*;
//! use engine_class_derive::EngineClass;
//!
//! #[derive(EngineClass, Default)]
//! pub struct PhysicsComponent {
//!     #[property(min = 0.0, max = 1000.0)]
//!     pub mass: f32,
//!
//!     #[property]
//!     pub friction: f32,
//! }
//! ```

extern crate self as pulsar_reflection;

pub mod registry;

// TypeId-keyed methods on reflected types (`#[reflect_methods]`).
pub mod methods;

// Dynamic (non-`EngineClass`) method dispatch — subsystems, singletons, etc.
pub mod dyn_registry;

// New runtime type reflection system
pub mod asset_refs;
pub mod conversions;
pub mod dynamic_types;
pub mod json_codec;
pub mod limits;
pub mod property_defaults;
pub mod runtime;
pub mod runtime_registry;
pub mod runtime_types;
pub mod trait_registry;
pub mod type_renderer;
pub mod type_traits;
pub mod value_tree;

// Primitive type implementations
pub mod prims;

pub use serde_json;
use serde_json::Value;
use std::any::Any;
use std::collections::HashMap;
use std::fmt;
#[cfg(feature = "prims-gpui")]
use std::sync::Arc;

// Re-export for convenience
pub use registry::{
    ComponentMethodRegistration, EngineClassRegistration, EngineClassRegistry, REGISTRY,
};

// Re-export dynamic (non-`EngineClass`) method dispatch
pub use dyn_registry::{
    DynDispatchError, DynMethodArgs, DynMethodCaller, DynMethodMetadata, DynMethodRegistration,
    DynMethodRegistry, DynMethodReturnValue, DYN_METHOD_REGISTRY,
};

// Re-export inventory for derive macro
pub use inventory;

// Re-export runtime type system
pub use asset_refs::{
    asset_kind_of, property_declares_events, AnimationGraphAssetKind, AnimationMontageAssetKind,
    AnimationSequenceAssetKind, AssetKind, AssetRef, AssetRefKindHint, BlendSpaceAssetKind,
    IkRetargeterAssetKind, IkRigAssetKind, ImageAssetKind, ImageRef, InputActionAssetKind,
    InputMapAssetKind, MaterialAssetKind, MaterialRef, PoseDatabaseAssetKind, PropertyEventsOptOut,
    RetargetProfileAssetKind, SkeletalMeshAssetKind, SkeletonAssetKind, TextureAssetKind,
    TextureRef, TextureSrc,
};
pub use conversions::{
    ConversionInfo, ConversionRegistration, ConversionRegistry, CONVERSION_REGISTRY,
};
pub use json_codec::{JsonDeserializer, JsonSerializer};
pub use limits::{LimitedNumber, PropertyLimits};
pub use property_defaults::PropertyDefaults;
pub use runtime_registry::{RuntimeTypeRegistration, RuntimeTypeRegistry, RUNTIME_TYPE_REGISTRY};
pub use runtime_types::{FieldInfo, RuntimeTypeInfo, TypeStructure, WrapperType};
pub use type_traits::{ReflectError, ReflectResult, Reflectable, TypeDeserializer, TypeSerializer};

// Re-export dynamic type system
pub use dynamic_types::{
    DynamicFieldInfo, DynamicTypeBuilder, DynamicTypeInfo, DynamicTypeRegistry, DynamicValue,
    TypeTag, DYNAMIC_TYPE_REGISTRY,
};

// Re-export the language-agnostic trait registry
pub use trait_registry::{
    trait_scope_key, TraitDescriptor, TraitImplementer, TraitMethodDescriptor,
    TraitParamDescriptor, TraitRegistry, TraitSnapshot, TRAIT_REGISTRY,
};

// Re-export type renderer system
pub use type_renderer::{
    register_type_renderer, RenderResult, TypeRenderer, TypeRendererRegistration,
    TypeRendererRegistry, TYPE_RENDERER_REGISTRY,
};

// Re-export derive macro
pub use methods::{
    find_method, methods_for, methods_of, CallError, MethodFlags, MethodInfo, MethodRegistry,
    ParamInfo, PassMode, Receiver, ReceiverKind, ReflectedMethod, TypeMethodRegistration, TypeRef,
    METHOD_REGISTRY,
};
pub use pulsar_reflection_derive::{pulsar_conversion, pulsar_type, reflect_methods, Reflectable};

// Re-export generic enum dropdown editor (auto-registered for all enums)
#[cfg(feature = "prims-gpui")]
pub use prims::core::enum_dropdown::enum_dropdown_editor;

/// Write-back callback: hands a new, concretely-typed value back to whatever
/// owns the underlying data (scene database, prefab asset, node property, …).
///
/// The `Box<dyn Any + Send>` always holds the property's own Rust type — the
/// same type its editor was registered for — so the receiving side can round
/// it through [`RuntimeTypeRegistry::serialize_json_for_any`] without knowing
/// what that type is.
#[cfg(feature = "prims-gpui")]
pub type PropertyWriteBack =
    Arc<dyn Fn(Box<dyn Any + Send>, &mut gpui::Window, &mut gpui::App) + Send + Sync>;

/// Arguments handed to a property editor's [factory](PropertyEditorFactory)
/// when it is first constructed for a given property.
///
/// Deliberately carries *no* widget state: an editor creates and owns whatever
/// child entities it needs, so the reflection crate — and the framework layer
/// above it — never learn that widgets exist at all.
pub struct PropertyEditorArgs<'a> {
    pub id_prefix: &'a str,
    pub class_name: &'a str,
    pub display_name: &'a str,
    pub prop_name: &'a str,
    pub type_info: &'static RuntimeTypeInfo,
    /// Current value as a type-erased reference.  Downcast to the concrete
    /// type this editor was registered for.
    ///
    /// This is the *only* value channel — there is deliberately no JSON view.
    /// Serialisation is the data source's concern, not the editor's.
    pub current_value: &'a dyn Any,
    /// The numbers the property takes. A value that is written back is within
    /// them; [`current_value`](Self::current_value) may not be.
    pub limits: PropertyLimits,
    #[cfg(feature = "prims-gpui")]
    pub write_back: PropertyWriteBack,
}

// ── Bound editor instances ────────────────────────────────────────────────────

/// A live property-editor instance: the renderable view plus a type-erased
/// hook for pushing a fresh value into it.
///
/// The framework caches one of these per property and calls `set_value` on
/// every render so externally-driven changes (undo, a viewport drag, another
/// panel) still reach the editor.  `set_value` receives the value as
/// `&dyn Any`; only the editor that produced the closure knows the concrete
/// type, which is what keeps widget knowledge out of the framework.
/// Pushes a fresh value into a bound property editor
/// ([`BoundPropertyEditor::set_value`]).
#[cfg(feature = "prims-gpui")]
pub type SetValueFn = Arc<dyn Fn(&dyn Any, &mut gpui::Window, &mut gpui::App) + Send + Sync>;

#[cfg(feature = "prims-gpui")]
#[derive(Clone)]
pub struct BoundPropertyEditor {
    /// Type-erased renderable handle to the editor entity.
    pub view: gpui::AnyView,
    /// Push a fresh value into the editor.  A no-op if the value is unchanged.
    pub set_value: SetValueFn,
    /// Content too large for one row, offered to the panel as rows of its own
    /// (see [`VirtualRows`]).  `None` for an editor that fits in its row.
    pub rows: Option<Arc<dyn VirtualRows>>,
}

/// An editor's content as rows of the panel's own list.
///
/// A property whose value is huge (a long array, a deeply nested struct)
/// cannot be one row: the panel would have to build all of it, or give it a
/// scroll area of its own.  Such an editor instead keeps its property row as
/// a header and offers the rest through this trait; the panel inserts the
/// rows right below the header in its single virtualized list and asks for
/// only the ones in view.  Rows may have any height.
///
/// Contract: [`row_count`](Self::row_count) must be cheap (it is read once
/// per panel render), and an editor tells the panel when it changes through
/// the callback given to [`on_change`](Self::on_change).
#[cfg(feature = "prims-gpui")]
pub trait VirtualRows: Send + Sync {
    /// Rows currently offered below the property's own row.
    fn row_count(&self, cx: &gpui::App) -> usize;

    /// Build row `index` (`0..row_count`).  Called only for rows in view.
    fn render_row(
        &self,
        index: usize,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> gpui::AnyElement;

    /// Register the panel's wake-up: call it whenever [`row_count`] changes
    /// or rows must be rebuilt (an element opened, closed, added, removed).
    ///
    /// [`row_count`]: Self::row_count
    fn on_change(&self, wake: Arc<dyn Fn(&mut gpui::App) + Send + Sync>);

    /// The host re-read the property's value from its source and it may have
    /// changed.  An editor that skips re-reading an unchanged-looking value
    /// every frame (to stay cheap on large values) must look again next time.
    fn mark_stale(&self) {}
}

#[cfg(feature = "prims-gpui")]
impl BoundPropertyEditor {
    /// Bind an editor entity together with a typed value-setter.
    ///
    /// `set` is invoked only when the incoming `&dyn Any` actually holds a `T`,
    /// so editors never have to write downcasting boilerplate themselves.
    pub fn new<T, V>(
        entity: gpui::Entity<V>,
        set: impl Fn(&mut V, &T, &mut gpui::Window, &mut gpui::Context<V>) + Send + Sync + 'static,
    ) -> Self
    where
        T: 'static,
        V: gpui::Render,
    {
        let for_set = entity.clone();
        Self {
            view: entity.into(),
            set_value: Arc::new(move |value, window, cx| {
                let Some(typed) = value.downcast_ref::<T>() else {
                    return;
                };
                for_set.update(cx, |editor, cx| set(editor, typed, window, cx));
            }),
            rows: None,
        }
    }

    /// Offer this editor's content to the panel as rows of its own list.
    pub fn with_rows(mut self, rows: Arc<dyn VirtualRows>) -> Self {
        self.rows = Some(rows);
        self
    }

    /// Bind an editor entity that has no value to refresh (read-only or
    /// self-contained editors).
    pub fn stateless<V: gpui::Render>(entity: gpui::Entity<V>) -> Self {
        Self {
            view: entity.into(),
            set_value: Arc::new(|_, _, _| {}),
            rows: None,
        }
    }
}

/// Constructs a property editor for one property.
///
/// Called once per `(owner, property)` pair; the resulting
/// [`BoundPropertyEditor`] is cached and reused for the lifetime of that pair.
/// The `&mut App` is enough to call `cx.new(...)`, which hands the editor a
/// correctly-typed `&mut Context<Self>` for creating child entities and
/// registering its own subscriptions.
#[cfg(feature = "prims-gpui")]
pub type PropertyEditorFactory =
    fn(&PropertyEditorArgs<'_>, &mut gpui::Window, &mut gpui::App) -> BoundPropertyEditor;

// ── UI property-editor hint ───────────────────────────────────────────────────

/// Type-erased hint that a concrete type has a registered GPUI property editor.
///
/// Submitted via `inventory::submit!` — either directly or by the
/// `editor = fn` argument on [`pulsar_type`].
///
/// The `fn_ptr` field stores a function pointer erased to `fn()` so that this
/// type remains free of GPUI dependencies.  The framework layer (`ui_common`)
/// is responsible for transmuting it back to [`PropertyEditorFactory`].
///
/// Storing as `fn()` (rather than `usize`) allows the `inventory::submit!`
/// static-initialiser to compile without triggering E0658 (fn ptr → int cast
/// is forbidden in const context since Rust 1.83).
///
/// # Safety contract
///
/// Only submit function pointers whose actual Rust type is
/// [`PropertyEditorFactory`].  The transmute in `ui_common` is safe by
/// construction as long as this invariant is upheld — which
/// [`erase_property_editor_fn_ptr`] enforces at compile time.
pub struct UiPropertyEditorHint {
    /// [`TypeId`](std::any::TypeId) of the type this editor handles.
    pub type_id: std::any::TypeId,
    /// Erased function pointer — actual type is [`PropertyEditorFactory`].
    /// Cast to `fn()` so it can appear in `const` / `static` initialisers.
    pub fn_ptr: fn(),
}

inventory::collect!(UiPropertyEditorHint);

/// Per-variant doc comments of a unit enum, in declaration order.
///
/// Emitted by `#[derive(Reflectable)]` when at least one variant has a
/// `///` doc comment; the enum dropdown shows the selected variant's text
/// as its tooltip. A variant without docs has an empty string.
pub struct EnumVariantDocs {
    pub type_id: std::any::TypeId,
    pub docs: &'static [&'static str],
}

inventory::collect!(EnumVariantDocs);

/// The variant docs registered for `type_id`, if any.
pub fn enum_variant_docs(type_id: std::any::TypeId) -> Option<&'static [&'static str]> {
    runtime::enum_docs()
        .iter()
        .find(|entry| entry.type_id == type_id)
        .map(|entry| entry.docs)
}

/// Erase a [`PropertyEditorFactory`] to the opaque `fn()` stored in
/// [`UiPropertyEditorHint::fn_ptr`].
///
/// All Rust function pointer types are pointer-sized, so transmuting between
/// them preserves size.  The input is intentionally constrained to the one
/// valid factory signature so registration sites fail fast at compile time
/// when a mismatched function is provided.
///
/// This is a `const fn` so it can be called inside `inventory::submit!`
/// static initialisers emitted by proc macros.
///
/// Gated behind `prims-gpui` (M3-alpha Task 2): the signature is GPUI-typed,
/// so it can only exist when the crate is compiled with GPUI available.
#[cfg(feature = "prims-gpui")]
pub const fn erase_property_editor_fn_ptr(f: PropertyEditorFactory) -> fn() {
    // SAFETY: all function pointers are pointer-sized, so this cast preserves
    // representation. The function signature is validated by the typed input.
    unsafe { std::mem::transmute(f) }
}

/// Trait for component-owned projection of reflection data into scene snapshot props.
///
/// This keeps per-component prop mapping logic modular and out of central systems.
pub trait ScenePropsProjector {
    /// Reflection class name this projector handles.
    const CLASS_NAME: &'static str;

    /// Apply component-derived props to the scene-level props map.
    ///
    /// `component_data == None` should clear or reset any props managed by this
    /// projector so stale values do not linger.
    fn apply_scene_props(props: &mut HashMap<String, Value>, component_data: Option<&Value>);
}

/// Inventory registration entry for scene props projectors.
pub struct ScenePropsApplierRegistration {
    pub class_name: &'static str,
    pub apply: fn(&mut HashMap<String, Value>, Option<&Value>),
}

inventory::collect!(ScenePropsApplierRegistration);

/// Apply registered scene-props logic for one component class.
///
/// Returns true if a registered applier handled this class.
pub fn apply_scene_props_for_class(
    class_name: &str,
    props: &mut HashMap<String, Value>,
    component_data: Option<&Value>,
) -> bool {
    for registration in runtime::scene_props() {
        if registration.class_name == class_name {
            (registration.apply)(props, component_data);
            return true;
        }
    }
    false
}

/// Return all registered scene-props applier class names.
pub fn registered_scene_props_classes() -> Vec<&'static str> {
    runtime::scene_props()
        .iter()
        .map(|r| r.class_name)
        .collect()
}

/// Core trait for all engine classes (components, actors, etc.)
///
/// This trait is automatically implemented by the `#[derive(EngineClass)]` macro.
/// It provides runtime reflection capabilities for automatic UI generation,
/// serialization, and property inspection. The derive implements its supertrait
/// [`PropertyDefaults`] too, from the same fields.
pub trait EngineClass: PropertyDefaults + Any + Send + Sync {
    /// Get the class name for display and serialization
    fn class_name() -> &'static str
    where
        Self: Sized;

    /// Get reflection metadata for all properties
    ///
    /// Returns a vector of PropertyMetadata describing each field marked with #[property]
    fn get_properties(&self) -> Vec<PropertyMetadata>;

    /// Get reflection metadata for all blueprint-callable methods
    ///
    /// Returns a vector of MethodMetadata describing each method exposed to blueprints.
    /// This includes both auto-generated property accessors and manually marked methods.
    fn get_methods() -> Vec<MethodMetadata>
    where
        Self: Sized,
    {
        Vec::new() // Default: no methods
    }

    /// Create default instance (used by object creation menu)
    fn create_default() -> Box<dyn EngineClass>
    where
        Self: Sized;

    /// Downcast to concrete type
    fn as_any(&self) -> &dyn Any;

    /// Downcast to mutable concrete type
    fn as_any_mut(&mut self) -> &mut dyn Any;

    /// Clone into a boxed trait object
    fn clone_boxed(&self) -> Box<dyn EngineClass>;

    /// Serialize this instance's *current* field values to JSON, in the same
    /// shape a component's own `#[derive(Serialize)]` produces (including
    /// `#[sub_props]` nesting -- this is the whole struct, not a per-property
    /// flat map).
    ///
    /// Overridden by `#[engine_class(..., serialize, ...)]`'s generated impl
    /// for classes that actually derive `Serialize`. The default here exists
    /// only so adding this method isn't a breaking change for classes that
    /// don't -- callers (the properties panel, `SceneDatabase`) that need
    /// this to succeed should treat `Err` as "this class doesn't support the
    /// typed JSON round trip," not as a bug.
    fn to_json(&self) -> Result<Value, String> {
        Err(format!(
            "{} does not support to_json (no `serialize` on #[engine_class(...)])",
            std::any::type_name::<Self>()
        ))
    }
}

/// Marker trait for structs that are sub-property groups, not standalone components.
///
/// Implemented automatically by `#[engine_class(no_register, ...)]`. Used by the parent
/// component's derive to enforce that `#[sub_props]` fields are never accidentally
/// registered as top-level components.
pub trait EngineSubProps: EngineClass {}

/// Reads a property's current value, type-erased ([`PropertyMetadata::getter`]).
pub type PropertyGetter = Box<dyn Fn(&dyn EngineClass) -> Box<dyn Any> + Send + Sync>;

/// Writes a property's new value, type-erased ([`PropertyMetadata::setter`]).
pub type PropertySetter = Box<dyn Fn(&mut dyn EngineClass, Box<dyn Any>) + Send + Sync>;

/// Metadata for a single property field
///
/// Contains all information needed to display and edit a property in the UI,
/// including getters/setters, type information, and constraints.
///
/// Now uses runtime type reflection instead of enum-based PropertyType!
pub struct PropertyMetadata {
    /// Field name (e.g., "mass")
    pub name: &'static str,

    /// Display name for UI (e.g., "Mass")
    pub display_name: String,

    /// Optional category for grouping (e.g., "Physics", "Rendering")
    pub category: Option<&'static str>,

    /// Optional hex color for the property category header (e.g., "#58A6FF").
    pub category_color: Option<&'static str>,

    /// Whether this property's category should start collapsed in UI.
    pub category_default_collapsed: bool,

    /// Order index from declared `#[category(...)]` attributes.
    pub category_order: Option<usize>,

    /// Whether a multiplayer server tells its clients of it
    /// (`#[property(replicated)]`).
    pub replicated: bool,

    /// The numbers it takes (`#[property(min = .., max = .., step = ..)]`). For
    /// whoever writes it from outside to keep: the setter takes any value.
    pub limits: PropertyLimits,

    /// Runtime type information (replaces PropertyType enum)
    pub type_info: &'static RuntimeTypeInfo,

    /// Getter closure to read current value (returns type-erased Any)
    pub getter: PropertyGetter,

    /// Setter closure to write new value (accepts type-erased Any)
    pub setter: PropertySetter,
}

impl fmt::Debug for PropertyMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PropertyMetadata")
            .field("name", &self.name)
            .field("display_name", &self.display_name)
            .field("category", &self.category)
            .field("category_color", &self.category_color)
            .field(
                "category_default_collapsed",
                &self.category_default_collapsed,
            )
            .field("category_order", &self.category_order)
            .field("replicated", &self.replicated)
            .field("limits", &self.limits)
            .field("type_info", &self.type_info)
            .finish()
    }
}

/// Metadata for a single method parameter.
#[derive(Debug, Clone)]
pub struct MethodParameter {
    pub name: &'static str,
    pub type_info: &'static RuntimeTypeInfo,
}

/// Metadata for a method return type.
#[derive(Debug, Clone)]
pub struct MethodReturnType {
    pub type_info: &'static RuntimeTypeInfo,
}

pub type MethodArgs = Vec<Box<dyn Any>>;
pub type MethodReturnValue = Option<Box<dyn Any>>;
pub type MethodCaller =
    Box<dyn Fn(&mut dyn EngineClass, MethodArgs) -> MethodReturnValue + Send + Sync>;

/// Metadata for a blueprint-callable method.
pub struct MethodMetadata {
    pub name: &'static str,
    pub display_name: String,
    pub category: Option<&'static str>,
    pub params: Vec<MethodParameter>,
    pub return_type: Option<MethodReturnType>,
    pub flags: MethodFlags,
    pub caller: MethodCaller,
}

impl fmt::Debug for MethodMetadata {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("MethodMetadata")
            .field("name", &self.name)
            .field("display_name", &self.display_name)
            .field("category", &self.category)
            .field("params", &self.params)
            .field("return_type", &self.return_type)
            .field("flags", &self.flags)
            .finish()
    }
}

// Primitive type registrations are now in the prims module

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_runtime_type_registry_primitives() {
        // Test that primitive types are registered
        let registry = &*RUNTIME_TYPE_REGISTRY;

        assert!(registry.get::<f32>().is_some());
        assert!(registry.get::<i32>().is_some());
        assert!(registry.get::<bool>().is_some());
        assert!(registry.get::<String>().is_some());
        assert!(registry.get::<[f32; 3]>().is_some());
        assert!(registry.get::<[f32; 4]>().is_some());

        // Verify f32 metadata
        let f32_info = registry.get::<f32>().unwrap();
        assert_eq!(f32_info.type_name, "f32");
        assert_eq!(f32_info.size, 4);
        assert!(f32_info.is_primitive());
    }

    // NOTE: Tests using #[derive(Reflectable)] cannot be placed inside this crate
    // due to the absolute path resolution issue. The derive macro works correctly
    // when used from external crates. See the integration tests for usage examples.
}
