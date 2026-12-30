    pub(in crate::solver2d) fn zoom_face(&self, side: Side, cell: usize) -> Option<[Real; 3]> {
        self.faces
            .binary_search_by_key(&(cell, side as usize), |face| (face.cell, face.side as usize))
            .ok()
            .and_then(|i| self.faces[i].zoom_trace)
    }

    pub(in crate::solver2d) fn zoom_refusal(&self) -> Option<&(Side, usize, Cell)> {
        self.zoom_refusal.as_ref()
    }

    // Only the terminal observation is evaluated separately. It supplies
    // traces at the last accepted state without accepting an update there.
    pub(in crate::solver2d) fn zoom_final(
        &mut self,
        study: &HydraulicStudy,
        time: Real,
        state: &State,
    ) {
        let Some(b) = study.boundaries.as_ref() else { return };
        let mut limits = Limits::default();
        let data =
            [&b.west, &b.east, &b.south, &b.north].map(|s| Forcing::at(s, time, &mut limits));
        for face in &mut self.faces {
            let axis = face.side.axis();
            let sign = if face.side.high() { 1.0 } else { -1.0 };
            let cell = state.cell(face.cell);
            face.zoom_trace = if face.free && cell.h.to_bits() == 0 {
                Some([0.0; 3])
            } else {
                Trace::new(study, face.cell, cell, axis, sign, data[face.side as usize])
                    .ok()
                    .map(|trace| zoom_global(axis, sign, &trace))
            };
        }
    }
