            }
            (path_written, path_subpaths) = (outlined.path, outlined.subpaths);
        }
        let mut said = false;
        // (A segment the file holds as a polyline has no route: it is not a connector, whatever cells the model holds.)
    let poly1d = change.one_d && matches!(shape.kind, Kind::Polyline | Kind::Path);
    let kind_agrees = if poly1d {
        !change.group
    } else {
        shape.kind.one_d() == change.one_d && (shape.kind == Kind::Connector) == change.connector && (shape.kind == Kind::Group) == change.group
    };
    if !kind_agrees {
        return Err(WriteError::Mismatch("the part holds another kind of element than the model's shape"));
    }
