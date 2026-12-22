}

/// Optional independent whole-model counts on the small import fixture. The production path uses changed chunks.
#[derive(Debug, Default, Clone, Copy)]
pub(crate) struct Peaks {
    pub values: u64,
    pub routing: u64,
    pub routing_scratch: u64,
}
            peaks.values = peaks.values.max(exact + scratch);
        } else if exact + scratch > peaks.routing {
            peaks.routing = exact + scratch;
            peaks.routing_scratch = scratch;
        }
