/// The kinds of picture a data address may be (S-R37).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        match mime.to_ascii_lowercase().as_str() {
            "image/png" => Some(Kind::Png),
            "image/jpeg" | "image/jpg" => Some(Kind::Jpeg),
            "image/gif" => Some(Kind::Gif),
            "image/bmp" => Some(Kind::Bmp),
            "image/webp" => Some(Kind::Webp),
            "image/svg+xml" => Some(Kind::Svg),
            _ => None,
        }
    }

        match self {
            Kind::Png => "image/png",
            Kind::Jpeg => "image/jpeg",
            Kind::Gif => "image/gif",
            Kind::Bmp => "image/bmp",
            Kind::Webp => "image/webp",
            Kind::Svg => "image/svg+xml",
        }
    }

        match self {
            Kind::Png => "png",
            Kind::Jpeg => "jpg",
            Kind::Gif => "gif",
            Kind::Bmp => "bmp",
            Kind::Webp => "webp",
            Kind::Svg => "svg",
        }
    }

    /// Whether the first bytes are this kind's (S-R37: a picture that is not what its type says is dropped).
        match self {
            Kind::Png => b.starts_with(b"\x89PNG\r\n\x1a\n"),
            Kind::Jpeg => b.starts_with(&[0xFF, 0xD8]),
            Kind::Gif => b.starts_with(b"GIF87a") || b.starts_with(b"GIF89a"),
            Kind::Bmp => b.starts_with(b"BM"),
            Kind::Webp => b.starts_with(b"RIFF") && b.get(8..12) == Some(b"WEBP"),
            Kind::Svg => svg_root(b).is_some(),
        }
    }
}

