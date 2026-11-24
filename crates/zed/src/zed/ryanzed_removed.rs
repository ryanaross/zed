//! fork: features RyanZed leaves out.
//!
//! The crates behind them are compiled out under `ryanzed_slim`. Actions that live in crates
//! RyanZed still links (`editor`, `zed_actions`, ...) are hidden from the command palette here.

use std::any::TypeId;

use command_palette_hooks::CommandPaletteFilter;
use gpui::App;

/// Namespaces whose actions are all compiled out, so the namespace test skips them.
#[cfg(test)]
pub(crate) const COMPILED_OUT_NAMESPACES: &[&str] = &[
    "bedrock", // fork: slim build
    // fork: no debugger
    "console",
    "new_process_modal",
    "variable_list",
    "diagnostics", // fork: no diagnostics
    // fork: no collab
    "channel_modal",
    "collab_panel",
];

/// Call after `command_palette::init`, which creates the filter.
pub fn init(cx: &mut App) {
    CommandPaletteFilter::update_global(cx, |filter, _| {
        // fork: no debugger
        filter.hide_namespace("debugger");
        filter.hide_namespace("debug_panel");
        filter.hide_action_types(&[
            TypeId::of::<editor::actions::ToggleBreakpoint>(),
            TypeId::of::<editor::actions::EnableBreakpoint>(),
            TypeId::of::<editor::actions::DisableBreakpoint>(),
            TypeId::of::<editor::actions::EditLogBreakpoint>(),
        ]);
        // fork: no diagnostics
        filter.hide_action_types(&[
            TypeId::of::<editor::actions::GoToDiagnostic>(),
            TypeId::of::<editor::actions::GoToPreviousDiagnostic>(),
            TypeId::of::<editor::actions::ToggleDiagnostics>(),
            TypeId::of::<editor::actions::ToggleInlineDiagnostics>(),
        ]);
        // fork: no collab. Not the whole `collab` namespace: the title bar keeps
        // `collab::SwitchBranch` and `collab::ToggleProjectMenu` there.
        filter.hide_namespace("client");
        filter.hide_action_types(&[
            TypeId::of::<workspace::OpenChannelNotes>(),
            TypeId::of::<workspace::OpenChannelNotesById>(),
            TypeId::of::<workspace::Mute>(),
            TypeId::of::<workspace::Deafen>(),
            TypeId::of::<workspace::LeaveCall>(),
            TypeId::of::<workspace::ShareProject>(),
            TypeId::of::<workspace::ScreenShare>(),
            TypeId::of::<workspace::CopyRoomId>(),
            TypeId::of::<workspace::FollowNextCollaborator>(),
            TypeId::of::<workspace::Unfollow>(),
        ]);
    });
}
