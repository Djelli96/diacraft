/// What the call has read, of the budgets it shares among its pictures.
#[derive(Default)]
        let limits = Limits::CEILING;
        let most = |what: &str, got: u64, max: usize| {
            Problem::failed(format!("the pictures make {got} {what} between them, and Convert to Group makes at most {max} in one step"))
        };
        if self.shapes > limits.max_shapes as u64 {
            return Err(most("shapes", self.shapes, limits.max_shapes));
        }
        if self.segments > limits.max_path_segments as u64 {
            return Err(most("path segments", self.segments, limits.max_path_segments));
        }
        Ok(())
    }
}

