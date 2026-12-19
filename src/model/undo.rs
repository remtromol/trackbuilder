use bevy::prelude::Resource;
use std::collections::VecDeque;

use crate::model::project::CircuitProject;

/// Bounded 50-step Undo/Redo stack snapped on pointer-up / edit-commit.
#[derive(Resource)]
pub struct UndoStack {
    capacity: usize,
    undo: VecDeque<CircuitProject>,
    redo: Vec<CircuitProject>,
}

impl UndoStack {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity,
            undo: VecDeque::with_capacity(capacity),
            redo: Vec::new(),
        }
    }

    pub fn push_commit(&mut self, previous: CircuitProject) {
        if self.undo.len() == self.capacity {
            self.undo.pop_front();
        }
        self.undo.push_back(previous);
        self.redo.clear();
    }

    pub fn can_undo(&self) -> bool {
        !self.undo.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo.is_empty()
    }

    pub fn undo(&mut self, current: &mut CircuitProject) -> bool {
        if let Some(prev) = self.undo.pop_back() {
            let old = std::mem::replace(current, prev);
            self.redo.push(old);
            true
        } else {
            false
        }
    }

    pub fn redo(&mut self, current: &mut CircuitProject) -> bool {
        if let Some(next) = self.redo.pop() {
            let old = std::mem::replace(current, next);
            self.undo.push_back(old);
            true
        } else {
            false
        }
    }
}
