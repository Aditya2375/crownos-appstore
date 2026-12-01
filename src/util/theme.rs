use crownui::{
    kit::Theme,
    prelude::{Color, IntoProp, Signal, bind},
};

/// A color property bound to one slot of `theme`.
pub fn tint(
    theme: Signal<Theme>,
    pick: impl Fn(&Theme) -> Color + 'static,
) -> impl IntoProp<Color> {
    bind(move |runtime| theme.with(runtime, &pick))
}

pub fn with_alpha(color: Color, alpha: f32) -> Color {
    Color { a: alpha, ..color }
}
