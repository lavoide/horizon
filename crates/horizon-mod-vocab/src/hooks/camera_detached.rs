//! The `camera_detached` hook: declarations the mod API generator reads (see `hooks/mod.rs`).

pub trait Hooks {
    /// Whether the camera counts as detached from the entity it follows this frame
    /// (`Camera.isDetached`): the entity pass then draws that entity as it does in third person,
    /// the local player's body or the mob a server attached the camera to. `detached` comes in
    /// true in third person and false in first person; set it to true to draw the camera entity
    /// in first person as well. A false answer in third person is ignored. Asked once a frame,
    /// before the entity pass. Only what is drawn follows: the camera's position, the
    /// first-person hand, where the player aims and `camera_type` stay as they are.
    /// `render_first_person_body` is not asked while the camera is detached. Client-side.
    /// Beyond NeoForge: there is no counterpart (mods change `Camera.isDetached` with a mixin).
    #[hook(
        side = "client",
        contract = "listen",
        cancellable = false,
        neoforge = "none (mods change Camera.isDetached with a mixin)"
    )]
    fn camera_detached();
}
