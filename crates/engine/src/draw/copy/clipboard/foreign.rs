use crate::memory::Hold;
use crate::stencil::Identity;
/// What a copy from another drawing knows besides its shapes: which of its masters' ids told them apart there, and the hold on the process's memory of what its fragment held.
#[derive(Debug)]
        let masters =
            masters.into_iter().map(|m| (m.id, Identity { unique_is_unique: m.unique_is_unique, base_is_unique: m.base_is_unique })).collect();
        Foreign { masters, _hold: Hold::new(diacraft_sheetxml::model::held_bytes_of([document], u64::MAX)) }
    }

