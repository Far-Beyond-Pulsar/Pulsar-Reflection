//! The property editor of every number type: a stepping number input that
//! keeps to the property's limits.

use crate::{LimitedNumber, PropertyLimits};

/// A number type a person can type.
pub(super) trait EditedNumber: LimitedNumber + Default + std::str::FromStr {
    /// `None`: a whole number.
    const DECIMALS: Option<usize>;

    /// `text` with nothing lost, or nothing.
    fn parse(text: &str) -> Option<Self> {
        text.trim().parse().ok().filter(|it: &Self| it.is_usable())
    }

    /// Not "inf" or "nan", which Rust reads as numbers.
    fn is_usable(&self) -> bool {
        true
    }

    fn text(self, decimals: usize) -> String;

    /// This and `by`, as near as the type has it.
    fn plus(self, by: f64) -> Self;
}

macro_rules! edited_floats {
    ($($ty:ty),*) => {
        $(impl EditedNumber for $ty {
            const DECIMALS: Option<usize> = Some(3);

            fn is_usable(&self) -> bool {
                self.is_finite()
            }

            fn text(self, decimals: usize) -> String {
                format!("{self:.decimals$}")
            }

            fn plus(self, by: f64) -> Self {
                self + by as $ty
            }
        })*
    };
}

macro_rules! edited_integers {
    ($($ty:ty),*) => {
        $(impl EditedNumber for $ty {
            const DECIMALS: Option<usize> = None;

            fn text(self, _: usize) -> String {
                self.to_string()
            }

            fn plus(self, by: f64) -> Self {
                // At least one, for a step below it would do nothing.
                let steps = by.abs().round().max(1.0) as $ty;
                if by < 0.0 {
                    self.saturating_sub(steps)
                } else {
                    self.saturating_add(steps)
                }
            }
        })*
    };
}

edited_floats!(f32, f64);
edited_integers!(i32, i64, u32, u64);

/// What is typed, kept to what may be written.
pub(super) struct Entry<T> {
    /// What the property has.
    value: T,
    limits: PropertyLimits,
}

impl<T: EditedNumber> Entry<T> {
    fn new(value: T, limits: PropertyLimits) -> Self {
        Self { value, limits }
    }

    fn text(&self) -> String {
        let decimals = T::DECIMALS.unwrap_or(0);
        // A step of 0.0005 is to be seen.
        let of_step = self.limits.step.filter(|step| *step > 0.0);
        let of_step = of_step.map_or(0, |step| (-step.log10()).ceil().max(0.0) as usize);
        self.value.text(decimals.max(of_step).min(9))
    }

    /// What to write as `text` is being typed. A number outside the limits is
    /// not: it may be the beginning of one within them, as 1 is of 15.
    fn typed(&mut self, text: &str) -> Option<T> {
        let typed = self.read(text)?;
        self.limits
            .allows_number(typed)
            .then(|| self.take(typed))
            .flatten()
    }

    /// What to write as the person is done with `text`: the nearest number
    /// within the limits.
    fn finished(&mut self, text: &str) -> Option<T> {
        let mut typed = self.read(text)?;
        self.limits.clamp_number(&mut typed);
        self.take(typed)
    }

    /// What to write as a button is pressed.
    fn stepped(&mut self, sign: f64) -> Option<T> {
        let step = self.limits.step.filter(|step| *step > 0.0).unwrap_or(1.0);
        let mut next = self.value.plus(sign * step);
        self.limits.clamp_number(&mut next);
        self.take(next)
    }

    /// The number a person typed. The text that is shown is rounded: nobody
    /// typed that.
    fn read(&self, text: &str) -> Option<T> {
        (text != self.text()).then(|| T::parse(text)).flatten()
    }

    fn take(&mut self, value: T) -> Option<T> {
        (self.value != value).then(|| {
            self.value = value;
            value
        })
    }
}

#[cfg(feature = "prims-gpui")]
mod editor {
    use gpui::{AppContext as _, Styled as _};
    use ui::{
        input::{InputEvent, InputState, NumberInput, NumberInputEvent, StepAction},
        Sizable as _,
    };

    use super::{EditedNumber, Entry};
    use crate::{BoundPropertyEditor, PropertyEditorArgs, PropertyWriteBack};

    /// Owns its `InputState` child entity and both of the subscriptions that
    /// feed it: text edits and increment/decrement clicks.
    struct NumberEditor<T> {
        label: String,
        input: gpui::Entity<InputState>,
        entry: Entry<T>,
        write_back: PropertyWriteBack,
        _subs: [gpui::Subscription; 2],
    }

    impl<T: EditedNumber + Send> NumberEditor<T> {
        fn new(
            args: &PropertyEditorArgs<'_>,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) -> Self {
            let value = args.current_value.downcast_ref::<T>().copied();
            let entry = Entry::new(value.unwrap_or_default(), args.limits);
            let input = cx.new(|cx| InputState::new(window, cx));
            input.update(cx, |state, cx| {
                state.set_value_silent(entry.text(), window, cx);
            });
            let subs = [
                cx.subscribe_in(&input, window, Self::on_input),
                cx.subscribe_in(&input, window, Self::on_step),
            ];
            Self {
                label: args.display_name.to_string(),
                input,
                entry,
                write_back: args.write_back.clone(),
                _subs: subs,
            }
        }

        fn on_input(
            &mut self,
            input: &gpui::Entity<InputState>,
            event: &InputEvent,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) {
            let text = input.read(cx).text().to_string();
            match event {
                // The text stays: the person is mid-edit and owns it.
                InputEvent::Change => {
                    let value = self.entry.typed(&text);
                    self.write(value, window, cx);
                }
                InputEvent::Blur | InputEvent::PressEnter { .. } => {
                    let value = self.entry.finished(&text);
                    // Also when nothing is written: the text may be no number.
                    self.show(window, cx);
                    self.write(value, window, cx);
                }
                _ => {}
            }
        }

        fn on_step(
            &mut self,
            _: &gpui::Entity<InputState>,
            event: &NumberInputEvent,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) {
            let NumberInputEvent::Step { action, .. } = event;
            let value = self.entry.stepped(match action {
                StepAction::Increment => 1.0,
                StepAction::Decrement => -1.0,
            });
            self.show(window, cx);
            self.write(value, window, cx);
        }

        fn write(
            &mut self,
            value: Option<T>,
            window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) {
            if let Some(value) = value {
                (self.write_back)(Box::new(value), window, cx);
            }
        }

        /// Write the value into the input. Silent, because the text is rounded:
        /// read back as an edit it would change the value.
        fn show(&self, window: &mut gpui::Window, cx: &mut gpui::Context<Self>) {
            let text = self.entry.text();
            self.input
                .update(cx, |state, cx| state.set_value_silent(text, window, cx));
        }
    }

    impl<T: 'static> gpui::Render for NumberEditor<T> {
        fn render(
            &mut self,
            _window: &mut gpui::Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl gpui::IntoElement {
            crate::prims::editor_row(
                &self.label,
                crate::prims::style::control_box(NumberInput::new(&self.input).xsmall().w_full()),
                cx,
            )
        }
    }

    /// The editor of a number property.
    pub(in crate::prims::core) fn number_editor<T: EditedNumber + Send>(
        args: &PropertyEditorArgs<'_>,
        window: &mut gpui::Window,
        cx: &mut gpui::App,
    ) -> BoundPropertyEditor {
        let entity = cx.new(|cx| NumberEditor::<T>::new(args, window, cx));
        // A value that changed elsewhere (undo, another panel, a gizmo).
        BoundPropertyEditor::new(
            entity,
            |editor: &mut NumberEditor<T>, value: &T, window, cx| {
                if editor.entry.take(*value).is_some() {
                    editor.show(window, cx);
                }
            },
        )
    }
}

#[cfg(feature = "prims-gpui")]
pub(super) use editor::number_editor;

#[cfg(test)]
mod tests {
    use super::*;

    fn entry<T: EditedNumber>(value: T, min: f64, max: f64, step: f64) -> Entry<T> {
        let limits = PropertyLimits {
            min: Some(min),
            max: Some(max),
            step: Some(step),
        };
        Entry::new(value, limits)
    }

    #[test]
    fn a_number_outside_the_limits_waits_until_the_person_is_done() {
        let mut mass = entry(20.0_f32, 10.0, 100.0, 1.0);
        assert_eq!(mass.typed("1"), None);
        assert_eq!(mass.typed("15"), Some(15.0));
        assert_eq!(mass.typed("150"), None);
        assert_eq!(mass.value, 15.0);
        assert_eq!(mass.finished("150"), Some(100.0));
        assert_eq!(mass.text(), "100.000");
        assert_eq!(mass.finished("nan"), None);
        assert_eq!(mass.finished("-"), None);
        assert_eq!(mass.value, 100.0);
    }

    /// Going through a field, or a value coming from elsewhere, writes nothing:
    /// not the rounded text, and not the limit in the place of a value that was
    /// saved outside it.
    #[test]
    fn nothing_is_written_that_nobody_typed() {
        let mut gain = entry(0.123_456_7_f32, 0.0, 1.0, 0.01);
        assert_eq!(gain.typed("0.123"), None);
        assert_eq!(gain.finished("0.123"), None);
        let mut old = entry(1500.0_f64, 0.0, 1000.0, 1.0);
        assert_eq!(old.finished("1500.000"), None);
        assert_eq!(old.finished("1501"), Some(1000.0));
    }

    #[test]
    fn a_button_moves_by_the_step_and_stops_at_the_limits() {
        let mut gain = entry(0.5_f32, 0.0, 1.0, 0.25);
        assert_eq!(gain.stepped(1.0), Some(0.75));
        assert_eq!(gain.stepped(1.0), Some(1.0));
        assert_eq!(gain.stepped(1.0), None);
        let mut count = entry(3_u32, 0.0, 10.0, 2.0);
        assert_eq!(count.stepped(-1.0), Some(1));
        assert_eq!(count.stepped(-1.0), Some(0));
        assert_eq!(count.stepped(-1.0), None);
        let mut free = Entry::new(i32::MAX, PropertyLimits::NONE);
        assert_eq!(free.stepped(1.0), None);
        assert_eq!(free.stepped(-1.0), Some(i32::MAX - 1));
    }

    #[test]
    fn a_small_step_is_seen() {
        assert_eq!(entry(0.0005_f32, 0.0, 1.0, 0.0005).text(), "0.0005");
        assert_eq!(entry(0.5_f32, 0.0, 1.0, 0.1).text(), "0.500");
        assert_eq!(entry(5_u32, 0.0, 9.0, 1.0).text(), "5");
    }
}
