use bevy::prelude::*;
use std::sync::{Arc, Mutex};

use crate::io::glb_export::export_project_glb;
use crate::model::project::CircuitProject;

#[derive(Debug, Clone)]
pub enum DialogOutcome {
    GlbExported(String),
    Error(String),
}

/// Dispatches `rfd::AsyncFileDialog` off the main Bevy update loop so the 3D viewport never stalls.
#[derive(Resource, Default)]
pub struct AsyncDialogChannel {
    outcomes: Arc<Mutex<Vec<DialogOutcome>>>,
}

impl AsyncDialogChannel {
    pub fn spawn_export_glb(&self, project: CircuitProject) {
        let outcomes = Arc::clone(&self.outcomes);
        std::thread::spawn(move || {
            let file = rfd::FileDialog::new()
                .add_filter("glTF Binary", &["glb"])
                .set_file_name(format!(
                    "{}.glb",
                    project.name.to_lowercase().replace(' ', "_")
                ))
                .save_file();

            if let Some(path) = file {
                let result = match export_project_glb(&project, &path) {
                    Ok(()) => DialogOutcome::GlbExported(path.display().to_string()),
                    Err(err) => DialogOutcome::Error(err),
                };
                if let Ok(mut guard) = outcomes.lock() {
                    guard.push(result);
                }
            }
        });
    }
}

pub fn poll_dialog_results(channel: Res<AsyncDialogChannel>) {
    if let Ok(mut guard) = channel.outcomes.lock() {
        for outcome in guard.drain(..) {
            match outcome {
                DialogOutcome::GlbExported(path) => info!("Exported Godot .glb to {path}"),
                DialogOutcome::Error(err) => error!("IO error: {err}"),
            }
        }
    }
}
