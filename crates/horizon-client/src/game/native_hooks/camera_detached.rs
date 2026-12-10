use super::*;

/// The hook points. Each does nothing in Horizon.
impl Game<'_> {
    /// Whether the camera counts as detached from the entity it follows this frame
    /// (`Camera.isDetached`): `detached` comes in true in third person; a mod sets it to true to
    /// have the entity pass draw the camera entity in first person too. Asked once a frame, before
    /// the entity pass.
    pub(in crate::game) fn native_camera_detached(&self, detached: &mut bool) {
        self.fire_camera_detached(detached);
    }
}
