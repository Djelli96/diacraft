/// A formula read: the operations, the equations it names, and its translation.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Compiled {
    /// The equations it names, in the order it names them (a name more than once is more than once).
    pub deps: Vec<u32>,
    /// The modifiers it names (`$n`), in the order it names them.
    pub mods: Vec<u32>,
    /// The ShapeSheet text of the formula, empty when the formula is in error.
    pub text: String,
    /// The error a formula that cannot be read is: `#NAME?`.
    pub error: Option<&'static str>,
    /// Whether the formula is one number written out (`5400`, `-2700`, `0.5`): such a parameter is a plain number in a cell, not a formula.
    pub plain: Option<f64>,
}

impl Compiled {
    /// The bytes of memory this formula holds while it is kept: its operations, the names it reads, and its translation. The caller charges
    /// them before it reads the next formula, so that the formulas of a shape that are held together are charged together.
    pub(crate) fn bytes(&self) -> usize {
        use std::mem::size_of;
        size_of::<Compiled>()
            .saturating_add(self.ops.capacity().saturating_mul(size_of::<Op>()))
            .saturating_add(self.deps.capacity().saturating_add(self.mods.capacity()).saturating_mul(size_of::<u32>()))
            .saturating_add(self.text.capacity())
    }

    /// Runs the program against the values of the equations it names (`values`, by index) and `env`. Each operation run is counted in
    /// `work`. An equation it names that has an error is the error.
    pub(crate) fn run(&self, env: &Env<'_>, values: &[Eval], work: &mut Work) -> Eval {
        if let Some(error) = self.error {
            return Eval::failed(error);
        }
                    continue;
                }
            };
            if !value.is_finite() {
                return Eval::failed("#NUM!");
            }
            (Some(value), true) => Eval::number(value),
            _ => Eval::failed("#NAME?"),
        }
    }
}

            Var::Left => env.vb.left,
            Var::Top => env.vb.top,
            Var::Right => env.vb.left + env.vb.width,
            Var::Bottom => env.vb.top + env.vb.height,
            Var::Width => env.vb.width,
            Var::Height => env.vb.height,
            Var::LogWidth => env.log.0,
            Var::LogHeight => env.log.1,
            Var::XStretch => env.stretch.0,
            Var::YStretch => env.stretch.1,
            Var::HasFill => f64::from(u8::from(env.has_fill)),
            Var::HasStroke => f64::from(u8::from(env.has_stroke)),
            Var::Pi => std::f64::consts::PI,
