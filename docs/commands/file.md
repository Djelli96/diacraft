
| Report (id) | Class read | Columns after the text |
|---|---|---|
| Inventory (`inventory`) | every shape of the page that comes from a master, and the connectors of the Connector tool | Master Name, Quantity: no text column, a row for each kind |
| Door schedule (`door-schedule`) | `Prop.ShapeType` Door | Door height, Door width, Door open percentage, Fire rating, Door number, Base elevation |
| Window schedule (`window-schedule`) | `Prop.ShapeType` Window | Window height, Window width, Window header height, Window within wall offset, Fire rating, Window number |
| Space report (`space-report`) | `Prop.ShapeType` Space | Name, Space ID, Department, Space use, Phone number, Occupancy, Capacity, Space height, Zones, Calculated area, Base elevation |
| Asset report (`asset-report`) | `Prop.ShapeClass` Asset, or `Prop.ShapeType` Asset, Computer or Printer | Name, Department, Asset number, Serial number, Manufacturer, Product number, Product description, Purchase date, Base elevation |
| Move report (`move-report`) | as the Asset report | Name, Department, Belongs to (read although the masters hold it hidden), Asset number |
| Equipment list (`equipment-list`) | `User.ShapeClass` Equipment | Description, Manufacturer, Material, Model; Displayed Text is the shape's text, else its tag |
| Pipeline list (`pipeline-list`) | `User.ShapeClass` Pipelines | Description, Line Size, Schedule, Design Pressure, Design Temperature, Quantity (1 for each row); Displayed Text is the shape's text, else its tag |
| Valve list (`valve-list`) | `User.ShapeClass` Valve | Description, Line Size, Valve Class, Manufacturer, Model; Displayed Text is the shape's text, else its tag, and nothing for the tag `V-0` |

    | The file | What the window does | Why, in its words |
    |---|---|---|
    | on a network path (`\\server\share`, `\\?\UNC\...`), as chosen or once its folder is made whole, a mapped network drive among them | the second question | it is on a network path |
    | named by a device or volume path, or one that does not lead to a drive letter | the second question | its path does not lead to a drive letter |
    | on a path of 260 characters or more | the second question | its path is longer than 259 characters |
    | on a drive whose root holds no `$Recycle.Bin` folder (often a removable drive, and perhaps a drive nothing was ever deleted from) | the second question | no Recycle Bin was found on drive E: |
    | behind a folder that is still a link once the path is made whole, or cannot be read (a volume mounted in a folder) | the second question | a folder in its path leads to another volume |
    | in a folder that cannot be made whole, or the top of a drive | a refusal, with no second question | its folder could not be reached; it is the top of a drive |
    | under a policy that turns the Recycle Bin off (`NoRecycleFiles` 1) | the second question | a policy of this computer turns the Recycle Bin off |
    | on a drive whose bin the current user set to remove files at once (`NukeOnDelete` not 0) | the second question | the Recycle Bin of drive C: is set to remove files at once |
    | larger than the bin of its drive may hold (`MaxCapacity` MB, less 64 KB) | the second question | it is larger than the 16 MB the Recycle Bin of drive C: may hold |
    | any other | the safety copy, then the Recycle Bin | |

