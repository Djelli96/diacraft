
/// The most folders a path holds: a category and three folders in it. The deepest path a public page gives is two.
pub const MAX_FOLDER_DEPTH: usize = 4;

    Folder { id: "process-engineering", name: names::folder("process-engineering"), parent: Some(&ENGINEERING), last: false };

pub static FOLDERS: [&Folder; 25] = [
    &BRAINSTORMING,
    &BUILDING_PLAN,
    &BUSINESS,
    &BUSINESS_PROCESS,
    &CHARTS_GRAPHS,
    &DATABASE,
    &DRAWING_AIDS,
    &DRILL_DOWN,
    &ELECTRICAL,
    &ENGINEERING,
    &FLOWCHART,
    &GENERAL,
    &ICONS,
    &INFOGRAPHICS,
    &MAP,
    &MAPS,
    &MECHANICAL,
    &NETWORK,
    &ORG_CHART,
    &PROCESS,
    &SCHEDULE,
    &SOFTWARE_SOFTWARE,
    &SOFTWARE,
    &WEB_DIAGRAM,
    &WIREFRAME,
];

/// A folder of the More Shapes menu: a category, or a folder inside one.
#[derive(Debug, PartialEq, Eq)]
pub struct Folder {
    /// A stable lowercase id, unique among the folders: a change of the name, or of its translation, changes nothing that keeps the id.
    pub id: &'static str,
    /// What a person reads ([`names::FOLDER_NAMES`]).
    pub name: &'static str,
    /// The folder it stands in; `None` for a category.
    pub parent: Option<&'static Folder>,
    /// Stands after the folders beside it, which are in alphabetical order.
}

impl Folder {
    /// A category, in its alphabetical place.
    const fn top(id: &'static str) -> Folder {
        Folder { id, name: names::folder(id), parent: None, last: false }
    }

    /// The folders from the category down to this one. At most [`MAX_FOLDER_DEPTH`] of them, the nearest to the category: a test holds every folder written here to that depth.
        let mut path: Vec<&'static Folder> = Vec::with_capacity(MAX_FOLDER_DEPTH);
        let mut next = Some(self);
        // A chain of parents that loops, which only a mistake in a table here makes, ends at twice the depth.
        while let Some(folder) = next.filter(|_| path.len() < MAX_FOLDER_DEPTH * 2) {
            path.push(folder);
            next = folder.parent;
        }
        path.reverse();
        path.truncate(MAX_FOLDER_DEPTH);
        path
    }

    /// The category the folder stands in: itself for a category.
/// Every folder of More Shapes: [`FOLDERS`] and then each family's.
pub fn all() -> impl Iterator<Item = &'static Folder> {
    FOLDERS.iter().copied().chain(FAMILIES.iter().flat_map(|family| family.folders.iter().copied()))
}

/// The folder with the id `id`, as the stencil index names it.
    all().find(|folder| folder.id == id)
}

/// The path of `folder` as a listing says it: `[{id, name}]` from the category down, with `last: true` on a folder that stands after its neighbours.
    Value::Array(
        folder
            .path()
            .into_iter()
            .map(|f| if f.last { json!({ "id": f.id, "name": f.name, "last": true }) } else { json!({ "id": f.id, "name": f.name }) })
            .collect(),
    )
}

#[cfg(test)]
