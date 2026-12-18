// Shared comparison controls and reference selection

use bevy::prelude::*;

use crate::{
    ComparisonEvent, ComparisonMode, ComparisonState, Config, GridLayoutState, ImageList, MoveImageEvent, ShortcutKeys,
    SplitState,
};

pub fn update_comparison(
    mut events: MessageReader<ComparisonEvent>,
    mut comparison: ResMut<ComparisonState>,
    mut split: ResMut<SplitState>,
    mut layout: ResMut<GridLayoutState>,
    images: Res<ImageList>,
    keys: Res<ButtonInput<KeyCode>>,
    shortcuts: Res<ShortcutKeys>,
    config: Res<Config>,
    mut moves: MessageWriter<MoveImageEvent>,
) {
    let mut mode = comparison.mode;
    let mut requested = None;
    for event in events.read() {
        match *event {
            ComparisonEvent::Mode(value) => mode = value,
            ComparisonEvent::Reference(entity) => requested = Some(entity),
        }
    }
    for (key, target) in [
        (&config.shortcut.toggle_flip, ComparisonMode::Flip),
        (&config.shortcut.toggle_split, ComparisonMode::Split),
    ] {
        if shortcuts.input.just_pressed(key.clone()) {
            mode = if mode == target { ComparisonMode::Off } else { target };
            break;
        }
    }
    let count = images.0.len();
    if count < 2 || keys.just_pressed(KeyCode::Escape) {
        mode = ComparisonMode::Off;
    }
    // Follow the entity through reordering, and its slot through review and reload.
    let slot = requested
        .and_then(|image| images.slot(image))
        .or_else(|| comparison.reference.and_then(|image| images.slot(image)))
        .unwrap_or(comparison.reference_slot.min(count.saturating_sub(1)));
    let reference = images.0.get(slot).copied();
    if comparison.mode != mode || comparison.reference != reference || comparison.reference_slot != slot {
        comparison.mode = mode;
        comparison.reference = reference;
        comparison.reference_slot = slot;
        moves.write(MoveImageEvent);
    }
    let hidden = (mode == ComparisonMode::Split).then_some(slot);
    // Pick a candidate on entry or a reference change, but respect later number selections.
    let reference_changed = layout.split_reference != hidden;
    if (count > 0 && layout.index >= count) || (reference_changed && hidden == Some(layout.index)) {
        // Choosing the current candidate as reference exchanges it with the previous reference.
        layout.index = layout
            .split_reference
            .filter(|&old| old < count && Some(old) != hidden)
            .unwrap_or(usize::from(hidden == Some(0)));
        moves.write(MoveImageEvent);
    }
    if reference_changed {
        layout.split_reference = hidden;
    }
    let preview = hidden.is_some() && keys.pressed(KeyCode::Space);
    if split.preview != preview {
        split.preview = preview;
        moves.write(MoveImageEvent);
    }
}
