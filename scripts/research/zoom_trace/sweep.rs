    pub(super) fn zoom_flux(&self, i: usize) -> [Real; 4] {
        [self.mass[i], self.normal_left[i], self.normal_right[i], self.tangent[i]]
    }

    pub(super) fn zoom_fields(&self, start: usize, len: usize) -> [&[Real]; 4] {
        let r = start..start + len;
        [
            &self.mass[r.clone()],
            &self.normal_left[r.clone()],
            &self.normal_right[r.clone()],
            &self.tangent[r],
        ]
    }
