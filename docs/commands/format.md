
| Parameter | Cells written |
|---|---|
| `fill` `#RRGGBB` | `FillForegnd`; `FillPattern` 1 unless it is 1 to 40 already; `FillGradientEnabled` 0 unless it is 0 |
| `fill` `none` | `FillPattern` 0; the colours are not touched |
| `line` `#RRGGBB` | `LineColor`; `LinePattern` 1 unless it is 1 to 23 already; `LineGradientEnabled` 0 unless it is 0 |
| `line` `none` | `LinePattern` 0 |
| `pattern` (0 to 23) | `LinePattern`; written after a `line` colour in the same call, so it wins |
| `begin_arrow`, `end_arrow` (0 to 45) | `BeginArrow`, `EndArrow` (254 names a master by `USE` and is not taken as a number) |
| `begin_marker`, `end_marker` (DiaCraft's line ends) | the design's master, and `BeginArrow` or `EndArrow` as `USE` with the value 254 |
| `dash_style` (DiaCraft's dash styles) | `LinePattern`, `LineCap` and the `User` row `DiaCraftDash` |
| `strike` | `Strikethru` 1 or 0 |
| `color` `#RRGGBB` | `Character` `Color` as `RGB(r,g,b)` |

## Reflection, glow, soft edges, bevel and 3-D rotation

