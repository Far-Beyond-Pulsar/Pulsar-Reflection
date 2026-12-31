//! [f32; 3] primitive type implementation (Vec3)

use crate::pulsar_type;

// M3-alpha Task 2 (audit follow-up): see bool.rs — `editor` is GPUI-typed and
// only present behind `prims-gpui`.
#[cfg_attr(
    feature = "prims-gpui",
    pulsar_type(
        serialize_json_with = serialize_vec3_json,
        deserialize_json_with = deserialize_vec3_json,
        editor = vec3_editor
    )
)]
#[cfg_attr(
    not(feature = "prims-gpui"),
    pulsar_type(
        serialize_json_with = serialize_vec3_json,
        deserialize_json_with = deserialize_vec3_json
    )
)]
type RegisteredVec3 = [f32; 3];

fn serialize_vec3_json(value: &[f32; 3]) -> crate::ReflectResult<serde_json::Value> {
    Ok(serde_json::json!([value[0], value[1], value[2]]))
}

fn deserialize_vec3_json(value: serde_json::Value) -> crate::ReflectResult<[f32; 3]> {
    let arr = value
        .as_array()
        .ok_or_else(|| crate::ReflectError::TypeMismatch {
            expected: "[f32; 3]",
            found: format!("{:?}", value),
        })?;

    if arr.len() != 3 {
        return Err(crate::ReflectError::TypeMismatch {
            expected: "[f32; 3]",
            found: format!("array of length {}", arr.len()),
        });
    }

    Ok([
        arr[0].as_f64().unwrap_or(0.0) as f32,
        arr[1].as_f64().unwrap_or(0.0) as f32,
        arr[2].as_f64().unwrap_or(0.0) as f32,
    ])
}

// ── Editor ────────────────────────────────────────────────────────────────────

/// Property editor for `[f32; 3]`: one number input per component.
///
/// Owns its three `InputState` child entities and the subscriptions that feed
/// it. An edit to one component writes the whole vector back.
#[cfg(feature = "prims-gpui")]
pub struct Vec3Editor {
    label: String,
    inputs: [gpui::Entity<ui::input::InputState>; 3],
    value: [f32; 3],
    limits: crate::PropertyLimits,
    write_back: crate::PropertyWriteBack,
    _subs: [gpui::Subscription; 3],
}

#[cfg(feature = "prims-gpui")]
impl Vec3Editor {
    fn new(
        args: &crate::PropertyEditorArgs<'_>,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> Self {
        use gpui::AppContext as _;
        use ui::input::{InputEvent, InputState};

        let value = args
            .current_value
            .downcast_ref::<[f32; 3]>()
            .copied()
            .unwrap_or([0.0; 3]);
        let inputs = value.map(|component| {
            let input = cx.new(|cx| InputState::new(window, cx));
            input.update(cx, |state, cx| {
                state.set_value_silent(format_component(component), window, cx);
            });
            input
        });
        let subs = std::array::from_fn(|index| {
            cx.subscribe_in(
                &inputs[index],
                window,
                move |this: &mut Self, input, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => {
                        let text = input.read(cx).text().to_string();
                        let typed = parse_component(&text);
                        // It may be the beginning of one within the limits.
                        if let Some(typed) = typed.filter(|it| this.limits.allows_number(*it)) {
                            this.commit(index, typed, window, cx);
                        }
                    }
                    InputEvent::Blur => {
                        let text = input.read(cx).text().to_string();
                        // The text of the value is rounded: nobody typed that.
                        if text != format_component(this.value[index]) {
                            if let Some(mut typed) = parse_component(&text) {
                                this.limits.clamp_number(&mut typed);
                                this.commit(index, typed, window, cx);
                            }
                        }
                        // Text that is no number was never written.
                        this.show(index, window, cx);
                    }
                    _ => {}
                },
            )
        });

        Self {
            label: args.display_name.to_string(),
            inputs,
            value,
            limits: args.limits,
            write_back: args.write_back.clone(),
            _subs: subs,
        }
    }

    /// Record a component the user typed and push the vector back.
    ///
    /// Does not rewrite the input text: the user is mid-edit and owns it.
    fn commit(
        &mut self,
        index: usize,
        component: f32,
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        if self.value[index] == component {
            return;
        }
        self.value[index] = component;
        (self.write_back)(Box::new(self.value), window, cx);
    }

    /// Accept a value that changed elsewhere (undo, another panel, a gizmo).
    ///
    /// Only the components that changed get new text, so a caret in another
    /// one stays where it is.
    fn set_value(
        &mut self,
        value: [f32; 3],
        window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) {
        for (index, component) in value.into_iter().enumerate() {
            if self.value[index] != component {
                self.value[index] = component;
                self.show(index, window, cx);
            }
        }
    }

    /// Write a component's value into its input. Silent, because the text is
    /// rounded: read back as an edit it would change the value.
    fn show(&mut self, index: usize, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
        let text = format_component(self.value[index]);
        self.inputs[index].update(cx, |state, cx| {
            state.set_value_silent(text, window, cx);
        });
    }
}

#[cfg(feature = "prims-gpui")]
fn format_component(component: f32) -> String {
    format!("{component:.3}")
}

/// The number typed into a component's input. `None` for text that is no
/// finite number (`f32` itself would read "inf" and "nan").
#[cfg(feature = "prims-gpui")]
fn parse_component(text: &str) -> Option<f32> {
    text.trim()
        .parse::<f32>()
        .ok()
        .filter(|component| component.is_finite())
}

#[cfg(feature = "prims-gpui")]
impl gpui::Render for Vec3Editor {
    fn render(
        &mut self,
        _window: &mut gpui::Window,
        cx: &mut gpui::Context<Self>,
    ) -> impl gpui::IntoElement {
        use ui::{input::TextInput, Sizable as _};

        let inputs = self
            .inputs
            .each_ref()
            .map(|input| TextInput::new(input).appearance(false).xsmall());
        crate::prims::editor_row(
            &self.label,
            crate::prims::style::vector_boxes(inputs, cx),
            cx,
        )
    }
}

#[cfg(feature = "prims-gpui")]
fn vec3_editor(
    args: &crate::PropertyEditorArgs<'_>,
    window: &mut gpui::Window,
    cx: &mut gpui::App,
) -> crate::BoundPropertyEditor {
    use gpui::AppContext as _;

    let entity = cx.new(|cx| Vec3Editor::new(args, window, cx));
    crate::BoundPropertyEditor::new(
        entity,
        |editor: &mut Vec3Editor, value: &[f32; 3], window, cx| {
            editor.set_value(*value, window, cx)
        },
    )
}

#[cfg(test)]
mod tests {
    use crate::{JsonDeserializer, JsonSerializer, Reflectable, RUNTIME_TYPE_REGISTRY};

    #[test]
    fn test_vec3_registered() {
        let info = RUNTIME_TYPE_REGISTRY.get::<[f32; 3]>().unwrap();
        assert_eq!(info.type_name, "[f32; 3]");
        assert_eq!(info.size, 12);
        assert_eq!(info.align, 4);
    }

    #[test]
    fn test_vec3_serialization() {
        let value: [f32; 3] = [1.0, 2.0, 3.0];
        let mut serializer = JsonSerializer::new();
        value.serialize(&mut serializer).unwrap();

        let json = serializer.as_json();
        let arr = json.as_array().unwrap();
        assert_eq!(arr.len(), 3);
        assert_eq!(arr[0].as_f64().unwrap(), 1.0);
        assert_eq!(arr[1].as_f64().unwrap(), 2.0);
        assert_eq!(arr[2].as_f64().unwrap(), 3.0);
    }

    #[test]
    fn test_vec3_deserialization() {
        let json = serde_json::json!([4.0, 5.0, 6.0]);
        let mut deserializer = JsonDeserializer::new(json);
        let value = <[f32; 3]>::deserialize(&mut deserializer).unwrap();
        assert_eq!(value, [4.0, 5.0, 6.0]);
    }

    #[test]
    fn test_vec3_clone_any() {
        let value: [f32; 3] = [7.0, 8.0, 9.0];
        let boxed = value.clone_any();
        assert_eq!(*boxed.downcast::<[f32; 3]>().unwrap(), [7.0, 8.0, 9.0]);
    }
}
