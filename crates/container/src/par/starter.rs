/// What a worker does as it starts, before it looks for a task: nothing, except in a test, which holds a worker back there as a loaded system is slow to start a thread (given
/// the worker's place in the order they were started, 0 for the first).
#[derive(Clone, Default)]
