    Picture(TextureHandle),
    NoPicture,
    Nothing,
}

impl Made {
        match probe {
            Probe::Image(image) => Made::Picture(ctx.load_texture(name, image, TextureOptions::LINEAR)),
            Probe::NoPicture => Made::NoPicture,
            Probe::Nothing => Made::Nothing,
        }
    }

        match self {
            Made::Picture(texture) => Some(texture.clone()),
            Made::NoPicture | Made::Nothing => None,
        }
    }
}

