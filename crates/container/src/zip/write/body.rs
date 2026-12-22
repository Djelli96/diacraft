        match self {
            Body::Stored(_) => Method::Stored,
            Body::Deflated(_) => Method::Deflated,
        }
    }

        match self {
            Body::Stored(data) => data,
            Body::Deflated(bytes) => bytes,
        }
    }
}

