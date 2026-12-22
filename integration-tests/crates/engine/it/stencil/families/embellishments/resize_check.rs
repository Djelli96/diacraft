        let (ax, ay) = (size.0 / frame.width, size.1 / frame.height);
        let f = if (ay - 1.0).abs() < 1e-12 {
            ax
        } else if (ax - 1.0).abs() < 1e-12 {
            ay
        } else {
            (ax * ay).sqrt()
        };
        let size = (frame.width * f, frame.height * f);
