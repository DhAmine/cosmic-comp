use smithay::{
    desktop::{LayerSurface, WindowSurfaceType, layer_map_for_output},
    output::Output,
    utils::Rectangle,
    reexports::wayland_protocols_wlr::layer_shell::v1::server::zwlr_layer_surface_v1::ZwlrLayerSurfaceV1,
};

use crate::{
    shell::{CosmicSurface, grabs::SeatMoveGrabState},
    state::State,
    utils::prelude::Global,
    wayland::protocols::overlap_notify::{
        OverlapNotifyHandler, OverlapNotifyState, delegate_overlap_notify,
    },
};

impl OverlapNotifyHandler for State {
    fn overlap_notify_state(&mut self) -> &mut OverlapNotifyState {
        &mut self.common.overlap_notify_state
    }

    fn layer_surface_from_resource(&self, resource: ZwlrLayerSurfaceV1) -> Option<LayerSurface> {
        self.common
            .layer_shell_state
            .layer_surfaces()
            .find(|l| l.shell_surface() == &resource)
            .and_then(|l| {
                let shell = self.common.shell.read();
                let outputs = shell.outputs();
                let ret = outputs.map(|o| layer_map_for_output(o)).find_map(|s| {
                    s.layer_for_surface(l.wl_surface(), WindowSurfaceType::ALL)
                        .cloned()
                });
                drop(shell);
                ret
            })
    }

    fn outputs(&self) -> impl Iterator<Item = Output> {
        let shell = self.common.shell.read();
        shell.outputs().cloned().collect::<Vec<_>>().into_iter()
    }

    fn moving_windows(&self) -> Vec<(CosmicSurface, Rectangle<i32, Global>)> {
        self.common
            .shell
            .read()
            .seats
            .iter()
            .filter_map(|seat| {
                let grab = seat.user_data().get::<SeatMoveGrabState>()?.lock().unwrap();
                let grab = grab.as_ref()?;
                Some((grab.window(), grab.geometry()))
            })
            .collect()
    }

    fn active_workspaces(
        &self,
    ) -> impl Iterator<Item = crate::wayland::protocols::workspace::WorkspaceHandle> {
        let shell = self.common.shell.read();
        shell
            .workspaces
            .sets
            .iter()
            .map(|(_, set)| set.workspaces[set.active].handle)
            .collect::<Vec<_>>()
            .into_iter()
    }
}

delegate_overlap_notify!(State);
