    refreshed: bool,
    lanes: Option<&'a Lanes>,
}

impl<'a> ObstacleRouting<'a> {
        ObstacleRouting { scene, work, refreshed: false, lanes }
    }

    /// Whether a connector of this style may take another path than the one its ends give.
        match style {
            PathStyle::RightAngle | PathStyle::Curved => true,
            PathStyle::Straight => self.lanes.is_some_and(|lanes| lanes.bends(id)),
            PathStyle::CentreToCentre => false,
        }
    }

    /// The second try of one connector, whose page `reader` reads.
        if self.work.left() == 0 {
            return Second::GivenUp(GivenUp::Work);
        }
        if !self.refreshed {
            self.scene.put_right(reader.doc(), page, self.work);
            self.refreshed = true;
        }
        if !self.scene.is_complete() {
            return Second::GivenUp(GivenUp::Work);
        }
        let lane = self.lanes.and_then(|lanes| lanes.of(asked.id));
        detour(self.scene, self.work, reader, asked, lane)
    }
}

/// Keeps the first path unless it meets an obstacle, and finds a way past it.
fn detour(scene: &Scene, work: &mut Work, reader: &Reader<'_>, asked: &Asked<'_>, lane: Option<&diacraft_layout::Lane>) -> Second {
    if scene.obstacles().is_empty() || !(2..=first_try::MAX_POINTS).contains(&asked.path.len()) {
        return Second::Clear;
    }
    let mut field = match Field::new(scene, work, (reader, asked.at), asked) {
        Ok(Some(field)) => field,
        Ok(None) => return Second::Clear,
        Err(given_up) => return Second::GivenUp(given_up),
    };
    let found = field.second(asked, lane);
    if field.work.is_spent() { Second::GivenUp(GivenUp::Work) } else { found }
}

