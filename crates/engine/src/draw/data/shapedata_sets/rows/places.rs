        if let Some(place) = self.of.get_mut(n) {
            *place = Some(field.row.clone());
        }
    }
}

