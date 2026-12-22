| Pin Pos | `shape.pin` |
| Begin X, Begin Y, End X, End Y | `shape.set_end`, one field at a time |
| Length | `shape.set_length` |


| Rule | What it says |
|---|---|
| | Each item is one shape, the back one first, with no groups inside. A fill and the line drawn round it at once, with the same path and clip, are one shape. |
| | A path is a shape with the box of the path and no turn, made by the maker the SVG reader uses. Four curves round an upright ellipse are one `Ellipse` row. Lines, dashes and letters take the smaller of the two scales of a stretched picture. |
| | A run of text is a text shape at the place, size, colour and turn the file gives. It keeps the family the file names, and its lines never break. A background is a rectangle behind it. |
| | A bitmap is a picture shape. A PNG, JPEG, BMP or GIF keeps its bytes, and raw pixels and a TIFF become a PNG. The part of the bitmap shown is held as a crop. |
| | A clip, or the edge of the frame, cuts a fill to the area both cover and hides what is wholly outside. Anything else it cuts stays whole and is counted. |
| | A file with no picture to give, one that draws nothing and one past the budgets are refused. Beside the shapes and segments, one call takes 100,000 characters and 256 million pixels out of metafiles. |


| Box | Cell | Reads and writes | Fits |
|---|---|---|---|
| Show shape handles, Show control handles, Show alignment box | `NoObjHandles`, `NoCtlHandles`, `NoAlignBox` | ticked is 0 | every shape |
| Resize behavior | `ResizeMode` | `group` 0, `reposition` 1, `scale` 2 | a two-dimensional shape |
| Connector can be split by shapes | `ShapeSplittable` | ticked is 1 | a connector or a line |
| Shape can split connectors | `ShapeSplit` | ticked is 1 | a two-dimensional shape |
| Non-printing shape, Add shape to groups on drop | `NonPrinting`, `IsDropSource` | ticked is 1 | every shape |
| Selection | `SelectMode` | `group_only` 0, `group_first` 1 (a cell nobody holds), `members_first` 2 | a group |
| Group data | `DisplayMode` | `hide` 0, `behind` 1, `front` 2 (a cell nobody holds) | a group |
| Edit text of group, Snap to member shapes | `IsTextEditTarget`, `IsSnapTarget` | ticked is 1, a cell nobody holds reads 1 | a group |
| Accept dropped shapes | `IsDropTarget` | ticked is 1, a cell nobody holds reads 0 | a group |

