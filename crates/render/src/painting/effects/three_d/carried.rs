/// The fill's outline and the line's path of a shape, carried by the projection of its front face, in the frame the straight map of that face
/// makes: drawn through that map, they are where the face is seen.
        let back = to_face.inverse();
        if !back.as_coeffs().iter().all(|c| c.is_finite()) {
            return None;
        }
        let carry = |local: &BezPath| warp.warp(&(to_paper * local.clone())).map(|path| back * path);
        Some(Carried { fill: carry(art.fill_local)?, stroke: carry(art.stroke_local)? })
    }
}

