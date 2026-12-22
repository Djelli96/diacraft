/// What a person may name to export to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
    Png,
    Svg,
    Pdf,
}

impl Picture {
    /// The picture a diagram is inside.
        match image {
            DrawioImage::Svg => Picture::Svg,
            DrawioImage::Png => Picture::Png,
        }
    }

        match path.extension()?.to_str()?.to_ascii_lowercase().as_str() {
            "png" => Some(Picture::Png),
            "svg" => Some(Picture::Svg),
            "pdf" => Some(Picture::Pdf),
            _ => None,
        }
    }

        match self {
            Picture::Png => "png",
            Picture::Svg => "svg",
            Picture::Pdf => "pdf",
        }
    }
}

