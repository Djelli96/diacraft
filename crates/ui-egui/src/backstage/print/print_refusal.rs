        EngineError::Failed { msg, .. }
        | EngineError::BadParams { msg, .. }
        | EngineError::StencilUnavailable { msg, .. }
        | EngineError::NotLoaded { msg, .. } => msg,
        EngineError::Internal { .. } => "DiaCraft met an internal problem while printing. Please report this bug.".to_owned(),
        other => other.to_string(),
