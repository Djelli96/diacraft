/// This thread's scope, to carry to work it hands to another thread: the window's reading of a file, its export and its print run on threads of their own, and the roots of
/// the request that started them are in force there ([`ScopeHandle::run`]).
#[derive(Clone, Debug, Default)]
pub struct ScopeHandle(Option<Scope>);

impl ScopeHandle {
    /// The scope of the calling thread.
    pub fn capture() -> ScopeHandle {
        ScopeHandle(SCOPE.with(|s| s.borrow().clone()))
    }

    /// Runs `f` in the captured scope.
    pub fn run<T>(self, f: impl FnOnce() -> T) -> T {
        with_scope(self.0, f)
    }

    /// Runs `f` as the work was first run, for work that is repeated later and on another thread (a stencil opened again in a drawing that is read): **in the captured scope
    /// and work that the person started stays the person's even when it is repeated inside a request (a request that has a drawing read opens the person's stencils again).
    pub fn run_replay<T>(self, f: impl FnOnce() -> T) -> T {
        match self.0 {
