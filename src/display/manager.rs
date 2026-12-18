// Copyright 2026 thiswasleftblank
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//     http://apache.org
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.

use super::{
    Display,
    DisplayError,
    DisplayId,
    DisplayInfo,
};

pub struct DisplayManager {
    displays: Vec<Box<dyn Display>>,
    next_id: u32,
}

impl DisplayManager {
    pub fn new() -> Self {
        Self {
            displays: Vec::new(),
            next_id: 0,
        }
    }

    pub fn allocate_id(&mut self) -> DisplayId {
        let id = DisplayId(self.next_id);
        self.next_id = self.next_id.wrapping_add(1);
        id
    }

    pub fn register(
        &mut self,
        display: Box<dyn Display>,
    ) -> DisplayId {
        let id = display.info().id;
        self.displays.push(display);
        id
    }

    pub fn count(&self) -> usize {
        self.displays.len()
    }

    pub fn is_empty(&self) -> bool {
        self.displays.is_empty()
    }

    pub fn displays(&self) -> impl Iterator<Item = &dyn Display> {
        self.displays.iter().map(|d| d.as_ref())
    }

    pub fn display_info(&self) -> Vec<&DisplayInfo> {
        self.displays.iter().map(|d| d.info()).collect()
    }

    pub fn get(&self, id: DisplayId) -> Result<&dyn Display, DisplayError> {
        self.displays
            .iter()
            .find(|d| d.info().id == id)
            .map(|d| d.as_ref())
            .ok_or(DisplayError::DisplayNotFound(id))
    }

    pub fn get_mut(
        &mut self,
        id: DisplayId,
    ) -> Result<&mut (dyn Display + '_), DisplayError> {
        match self.displays.iter_mut().find(|d| d.info().id == id) {
            Some(display) => Ok(display.as_mut()),
            None => Err(DisplayError::DisplayNotFound(id)),
        }
    }

    pub fn present_all(&mut self) -> Result<(), DisplayError> {
        for display in &mut self.displays {
            display.present()?;
        }

        Ok(())
    }
}

impl Default for DisplayManager {
    fn default() -> Self {
        Self::new()
    }
}