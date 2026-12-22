
/// The extensions of an SVG: File, Open of one starts a new drawing holding one picture.

/// Scene drawings and saved clipboard payloads, recognized by their JSON contents.

/// The legacy XML drawing format's drawing, which opens as a new drawing.

/// The extensions of the stencil files `stencil.open` takes.
    ("DiaCraft drawings", &DIACRAFT_EXTENSIONS),
    ("Visio and OpenDocument drawings, stencils and templates", &OTHER_EXTENSIONS),
    ("draw.io diagrams (*.drawio, *.dio)", &DRAWIO_EXTENSIONS),
    ("SVG drawings (*.svg, *.svgz)", &SVG_EXTENSIONS),
    ("Excalidraw scenes (*.excalidraw, *.json)", &SCENE_EXTENSIONS),
    ("DOT graphs (*.dot, *.gv)", &DOT_EXTENSIONS),
    ("GraphML graphs (*.graphml)", &GRAPHML_EXTENSIONS),
    ("BPMN process models (*.bpmn)", &BPMN_EXTENSIONS),
    ("Mermaid flowcharts (*.mmd, *.mermaid)", &MERMAID_EXTENSIONS),
    ("Visio 2003-2010 XML Drawing (.vdx)", &LEGACY_DRAWING_EXTENSIONS),
    ("Visio 2003-2010 XML Stencil (.vsx)", &LEGACY_STENCIL_EXTENSIONS),
    ("Visio 2003-2010 XML Template (.vtx)", &LEGACY_TEMPLATE_EXTENSIONS),
