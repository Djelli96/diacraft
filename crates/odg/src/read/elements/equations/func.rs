/// One function of one argument, or two.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
        Some(match name {
            "abs" => (Func::Abs, 1),
            "sqrt" => (Func::Sqrt, 1),
            "sin" => (Func::Sin, 1),
            "cos" => (Func::Cos, 1),
            "tan" => (Func::Tan, 1),
            "atan" => (Func::Atan, 1),
            "min" => (Func::Min, 2),
            "max" => (Func::Max, 2),
            "atan2" => (Func::Atan2, 2),
            _ => return None,
        })
    }

    /// The ShapeSheet function the translation calls.
        match self {
            Func::Abs => "ABS",
            Func::Sqrt => "SQRT",
            Func::Sin => "SIN",
            Func::Cos => "COS",
            Func::Tan => "TAN",
            Func::Atan => "ATAN",
            Func::Min => "MIN",
            Func::Max => "MAX",
            Func::Atan2 => "ATAN2",
        }
    }
}

