        let at = self.view.to_page(self.area, self.last);
        self.edges.changed(self.initial, (at.0 - self.start.0, at.1 - self.start.1))
    }
}

