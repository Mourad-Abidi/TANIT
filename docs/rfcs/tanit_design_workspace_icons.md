# Tanit CAD — Design Workspace SVG Icons

374 ribbon entries across 10 tabs, plus 12 viewport and history controls. Order follows the ribbon source: tab › group › tool.

All icons are standalone: CSS classes are inlined as attributes, accent is `#2EA043`, base stroke is `currentColor`. Dark-theme surface colours are not included (knock-out circles use `#F6F8FA`).

## Contents

- [1. Model](#1-model) — 90 entries
- [2. Sketch (contextual: only while editing a sketch)](#2-sketch-contextual-only-while-editing-a-sketch) — 90 entries
- [3. Surface](#3-surface) — 35 entries
- [4. Assemble](#4-assemble) — 26 entries
- [5. Insert](#5-insert) — 23 entries
- [6. Inspect](#6-inspect) — 26 entries
- [7. Manage](#7-manage) — 22 entries
- [8. View](#8-view) — 29 entries
- [9. Sheet Metal](#9-sheet-metal) — 21 entries
- [10. Weldments](#10-weldments) — 12 entries
- [Appendix: viewport and history controls](#appendix-viewport-and-history-controls) — 12 entries
- [Shared icons](#shared-icons)
- [Missing icons](#missing-icons)

## 1. Model

### Model › Sketch

#### Create Sketch
key `sketch` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M7 16l2.5-7 6 2.5 1.5 4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="7" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3D Brush
key `brush` · Ribbon + dropdown · shortcut `W`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c3-11 6-11 9-4s6 4 9-6" stroke="#2EA043"/>
  <circle cx="3" cy="17" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3D Sketch
key `sk3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M7 14c2-4 4 0 6-3s3 0 4-2" stroke="#2EA043"/>
</svg>
```

#### Edit Sketch
key `editsk` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.30000000000000027 0.30000000000000027) scale(0.85)">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M7 16l2.5-7 6 2.5 1.5 4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="7" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
  </g>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M16 20l.5-2 3-3 1.5 1.5-3 3z" stroke="#2EA043"/>
</svg>
```

#### 3D Line
key `line3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 19L19 5" stroke="#2EA043"/>
  <circle cx="5" cy="19" r="1.8" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="5" r="1.8" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3D Arc
key `arc3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 19A14 14 0 0 1 19 5" stroke="#2EA043"/>
  <circle cx="5" cy="19" r="1.8" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="5" r="1.8" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3D Spline
key `spl3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 18c4 0 3-12 8-12s4 12 8 12" stroke="#2EA043"/>
  <circle cx="4" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="6" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="20" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3D Control Point Spline
key `cps3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 18l5-12h6l5 12" stroke-dasharray="2.4 2"/>
  <path d="M4 18c3-14 13-14 16 0" stroke="#2EA043"/>
</svg>
```

#### 3D Blend Curve
key `blend` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h6M15 6h6"/>
  <path d="M9 18c6 0 0-12 6-12" stroke="#2EA043"/>
</svg>
```

#### 3D Point
key `pt` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M12 3v5M12 16v5M3 12h5M16 12h5"/>
</svg>
```

### Model › Create

#### Extrude
key `extrude` · Ribbon + dropdown · shortcut `E`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3.6000000000000005 7.6000000000000005) scale(0.7)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M12 8V2M9.5 4.5L12 2l2.5 2.5" stroke="#2EA043"/>
</svg>
```

#### Revolve
key `revolve` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2v20" stroke-dasharray="2.4 2"/>
  <path d="M12 5h5v14h-5" stroke="#2EA043"/>
  <path d="M17 5c4 0 4 14 0 14"/>
</svg>
```

#### Hole
key `hole` · Ribbon + dropdown · shortcut `H`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <ellipse cx="12" cy="7.5" rx="3.5" ry="1.9" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Cell Grid
key `cell` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M8 5.2l8 4.5M16 5.2l-8 4.5M8 9.8v8M16 9.8v8" stroke="#2EA043"/>
</svg>
```

#### Sweep
key `sweep` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 16h5v5H2z"/>
  <path d="M7 19c8 0 0-12 8-12h6" stroke="#2EA043"/>
</svg>
```

#### Loft
key `loft` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 5l3 1.5L15 5l-3-1.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 18l9 4 9-4-9-4z"/>
  <path d="M9 5L3 18M15 5l6 13M12 6.5V14"/>
</svg>
```

#### Box
key `box` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
</svg>
```

#### Cylinder
key `cyl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="12" cy="6" rx="7" ry="3"/>
  <path d="M5 6v12a7 3 0 0 0 14 0V6"/>
</svg>
```

#### Sphere
key `sphere` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M3 12a9 3.5 0 0 0 18 0"/>
  <path d="M3 12a9 3.5 0 0 1 18 0" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Torus
key `torus` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="12" cy="12" rx="9.5" ry="6"/>
  <path d="M7 12.3c2.5 2.5 7.5 2.5 10 0"/>
  <path d="M8 11.2c2.2-2 5.8-2 8 0"/>
</svg>
```

#### Cone
key `cone` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3L4 17M12 3l8 14"/>
  <ellipse cx="12" cy="17" rx="8" ry="3.5"/>
</svg>
```

#### Pipe
key `pipe` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4v8a8 8 0 0 0 8 8h8M9 4v5a5 5 0 0 0 5 5h6"/>
  <ellipse cx="6.5" cy="4" rx="2.5" ry="1.2"/>
  <ellipse cx="20" cy="17" rx="1" ry="3"/>
</svg>
```

#### Bounding Solid
key `bound` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z" stroke-dasharray="2.4 2"/>
  <g transform="translate(6.6000000000000005 6.6000000000000005) scale(0.45)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
</svg>
```

#### Thread
key `thread` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 4v16M17 4v16M7 4h10M7 20h10"/>
  <path d="M7 8l10 2.5M7 12l10 2.5M7 16l10 2.5" stroke="#2EA043"/>
</svg>
```

#### Boundary Fill
key `bfill` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z" stroke-dasharray="2.4 2"/>
  <path d="M7 10v4l5 3 5-3v-4l-5-3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Coil
key `coil` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 5h12c3 0 3 3.5 0 3.5H7c-3 0-3 3.5 0 3.5h10c3 0 3 3.5 0 3.5H7c-3 0-3 3.5 0 3.5h12" stroke="#2EA043"/>
</svg>
```

#### Rib
key `rib` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20h18M3 20V4"/>
  <path d="M3 8l12 12H3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Web
key `web` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z"/>
  <path d="M3 12h18M12 3v18M7 7l10 10" stroke="#2EA043"/>
</svg>
```

#### Emboss
key `emboss` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 13c6 4 12 4 18 0v5c-6 4-12 4-18 0z"/>
  <path d="M8 11c1-6 7-6 8 0" stroke="#2EA043"/>
</svg>
```

#### Dome
key `dome` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h18v3H3z"/>
  <path d="M5 18a7 10 0 0 1 14 0" stroke="#2EA043"/>
</svg>
```

#### Boss
key `boss` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="12" cy="8" rx="6" ry="2.8"/>
  <path d="M6 8v9a6 2.8 0 0 0 12 0V8"/>
  <ellipse cx="12" cy="8" rx="2.2" ry="1" stroke="#2EA043"/>
</svg>
```

#### Lip
key `lip` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4v10h6v5h10" stroke="#2EA043"/>
  <path d="M9 4v6h6v4h5"/>
</svg>
```

#### Snap Fit
key `snap` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h4v18H3z"/>
  <path d="M7 8h10l3 3-3 3h-2v-3H7" stroke="#2EA043"/>
</svg>
```

#### Rest
key `rest` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21L21 8"/>
  <path d="M9 15h7v-4H9z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Shaft Spline
key `gear` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
</svg>
```

### Model › Modify

**— Edges —**

#### Fillet
key `fillet` · Ribbon + dropdown · shortcut `F`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4H20V12" stroke-dasharray="2.4 2"/>
  <path d="M4 4H8A12 12 0 0 1 20 16V20H4z" fill="#2EA043" fill-opacity=".16" stroke-width="2"/>
  <path d="M8 4A12 12 0 0 1 20 16" stroke="#2EA043" stroke-width="2.5"/>
</svg>
```

#### Chamfer
key `chamfer` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M14 4H20V10" stroke-dasharray="2.4 2"/>
  <path d="M4 4H10L20 14V20H4z" fill="#2EA043" fill-opacity=".16" stroke-width="2"/>
  <path d="M10 4L20 14" stroke="#2EA043" stroke-width="2.5"/>
</svg>
```

#### Vertex Chamfer
key `vcham` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M10 10.9L14 10.9 12 14.2z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

**— Faces —**

#### Press Pull
key `pp` · Ribbon + dropdown · shortcut `Q`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3.3600000000000003 7.36) scale(0.72)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M12 9V1.5M9 4l3-2.5L15 4" stroke="#2EA043"/>
</svg>
```

#### Draft
key `draft` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 21h14M9 3h10v18"/>
  <path d="M9 3L5 21" stroke="#2EA043"/>
  <path d="M9 3v18" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Offset Face
key `offface` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 17l8 4 8-4-8-4z"/>
  <path d="M4 17v-4M20 17v-4M12 21v-4" stroke-dasharray="2.4 2"/>
  <path d="M4 10l8-4 8 4-8 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Transform Face
key `xface` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 10v6l8 4 8-4v-6M12 14v6"/>
  <path d="M4 10l8-4 8 4-8 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <g transform="translate(6.6000000000000005 2.6000000000000005) scale(0.45)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

#### Replace Face
key `rface` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 10v6.5l8 4.5 8-4.5V10M12 14.5V21"/>
  <path d="M4 10c3-5 5 2 8 4.5 3-2.5 5-9.5 8-4.5" stroke="#2EA043"/>
</svg>
```

#### Split Face
key `splitface` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M8 5.3l8 4.4" stroke="#2EA043"/>
</svg>
```

#### Delete Face
key `delface` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M12 3l8 4.5-8 4.5-4.5-4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

**— Bodies —**

#### Shell
key `shell` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7.5v9l9 4.5 9-4.5v-9M12 12v9M3 7.5L12 3l9 4.5-9 4.5z"/>
  <path d="M6.5 8l5.5-2.8 5.5 2.8-5.5 2.8z" stroke="#2EA043"/>
</svg>
```

#### Combine
key `combine` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h12v12H3z"/>
  <path d="M9 9h12v12H9z"/>
  <path d="M9 9h6v6H9z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Finger Joint
key `finger` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21h18v-4H3z"/>
  <path d="M5 17v-7h3v7M10 17v-7h4v7M16 17v-7h3v7" stroke="#2EA043"/>
</svg>
```

#### Split Body
key `splitbody` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M2 11l10 5 10-5-10-5z" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Scale
key `scale` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z" stroke-dasharray="2.4 2"/>
  <g transform="translate(3.6000000000000005 9.600000000000001) scale(0.45)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M13 11l5-5M14 6h4v4" stroke="#2EA043"/>
</svg>
```

#### Remove
key `trash` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7"/>
</svg>
```

**— Specialize —**

#### Convert to Sheet Metal
key `sheetc` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.3999999999999995 1.3999999999999995) scale(0.55)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M13 11h4M15 9l2 2-2 2" stroke="#2EA043"/>
  <path d="M10 20l6-3 6 3-6 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Dogbone
key `dogbone` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3v18h17"/>
  <circle cx="7" cy="17" r="3.2" stroke="#2EA043"/>
</svg>
```

#### Tab and Slot
key `tabslot` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 11h6V5h6v6h6" stroke="#2EA043"/>
  <path d="M9 17h6v4H9z" stroke-dasharray="2.4 2"/>
</svg>
```

#### Delete
key `trash` · Dropdown only · shortcut `Delete`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7"/>
</svg>
```

### Model › Arrange

#### Move / Copy
key `move` · Ribbon + dropdown · shortcut `M`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0 0) scale(1)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

#### Mirror
key `mirror` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20L9 6v14zM21 20L15 6v14z"/>
  <path d="M12 2v20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Rectangular Pattern
key `pat` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Align
key `align` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3v18"/>
  <path d="M4 6h13v5H4zM4 14h8v5H4z" stroke="#2EA043"/>
</svg>
```

#### Align Scan
key `alignscan` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3v18"/>
  <path d="M4 6c5-2 8 2 13 0v5c-5 2-8-2-13 0zM4 14c4-1 5 1 8 0v5c-3 1-4-1-8 0z" stroke="#2EA043"/>
</svg>
```

#### Circular Pattern
key `circ` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12.0" cy="4.0" r="1.7"/>
  <circle cx="17.7" cy="6.3" r="1.7"/>
  <circle cx="20.0" cy="12.0" r="1.7"/>
  <circle cx="17.7" cy="17.7" r="1.7"/>
  <circle cx="12.0" cy="20.0" r="1.7"/>
  <circle cx="6.3" cy="17.7" r="1.7"/>
  <circle cx="4.0" cy="12.0" r="1.7"/>
  <circle cx="6.3" cy="6.3" r="1.7"/>
  <circle cx="12" cy="12" r="1.3" fill="#2EA043" stroke="none"/>
</svg>
```

#### Pattern on Path
key `pathp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18c6 0 3-12 9-12s3 12 9 12" stroke-dasharray="2.4 2"/>
  <circle cx="3" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="7" cy="14" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="6" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="17" cy="14" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

### Model › Configure

#### Change Parameters
key `fx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Display Configuration Table
key `table` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

#### Configure
key `fx` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

### Model › Construct

**— Planes —**

#### Plane
key `plane` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Offset Plane
key `pOff` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 11l8 4.5-8 4.5-8-4.5z" stroke-dasharray="2.4 2"/>
  <path d="M12 3l8 4.5-8 4.5-8-4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Plane at Angle
key `pAng` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21h13"/>
  <path d="M4 19L9 5l12 3-5 11z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Midplane
key `pMid` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l7 3.5-7 3.5-7-3.5z"/>
  <path d="M12 9.5l7 3.5-7 3.5-7-3.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M12 16l7 3.5-7 3.5-7-3.5z"/>
</svg>
```

#### Plane Through Two Edges
key `p2e` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 9l8-4 10 10-8 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 9l8-4M13 19l8-4" style="stroke-width:2.6"/>
</svg>
```

#### Plane Through Axis And Point
key `pAxPt` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M12 1v20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="16" cy="11.5" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Plane Through Three Points
key `p3pt` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="12" cy="4" r="1.7" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="9" r="1.7" fill="#2EA043" stroke="none"/>
  <circle cx="3" cy="9" r="1.7" fill="#2EA043" stroke="none"/>
</svg>
```

#### Tangent Plane
key `pTan` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="9" cy="6" rx="5" ry="2"/>
  <path d="M4 6v11a5 2 0 0 0 10 0V6"/>
  <path d="M16 4l5 2v12l-5-2z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Plane Along Path
key `pPath` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 19c7 0 3-12 11-12h8" stroke="#2EA043"/>
  <path d="M11 14l1.5-9 5 1.5L16 15z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Perpendicular Plane
key `pPerp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18l9 4 9-4-9-4z"/>
  <path d="M7 4l10-1v14L7 18z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Plane Through Point, Square To Line
key `pPtSq` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21L21 5" stroke="#2EA043"/>
  <path d="M8 10l5-3 5 3-5 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="13" cy="10" r="1.5" fill="#2EA043" stroke="none"/>
</svg>
```

**— Axes —**

#### Axis
key `axis` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 21V13M5 21h8"/>
  <path d="M5 13V2" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Axis Through Cylinder/Cone/Torus
key `axCyl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="12" cy="6" rx="7" ry="3"/>
  <path d="M5 6v12a7 3 0 0 0 14 0V6"/>
  <path d="M12 .5v23" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Axis Perpendicular To Face or Plane
key `axPerp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17l9 4.5 9-4.5-9-4.5z"/>
  <path d="M12 1v16" stroke="#2EA043"/>
</svg>
```

#### Axis Through Two Planes
key `ax2pl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 8l9 4v9L3 17zM21 8l-9 4v9l9-4z"/>
  <path d="M12 12v9" stroke="#2EA043"/>
</svg>
```

#### Axis Through Two Points
key `ax2pt` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20L20 4" stroke="#2EA043"/>
  <circle cx="8" cy="16" r="1.9" fill="#2EA043" stroke="none"/>
  <circle cx="16" cy="8" r="1.9" fill="#2EA043" stroke="none"/>
</svg>
```

#### Axis Through Edge
key `axEdge` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M12 12v9" stroke="#2EA043"/>
  <path d="M12 12V3" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

**— Points —**

#### Point
key `pt` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M12 3v5M12 16v5M3 12h5M16 12h5"/>
</svg>
```

#### Point At Vertex
key `ptV` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point Through Two Edges
key `pt2e` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6l18 12M3 18L21 6"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point Through Three Planes
key `pt3p` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9" stroke-dasharray="2.4 2"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point At Center Of Circle/Sphere/Torus
key `ptC` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point At Edge And Plane
key `ptEP` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 9l9 5-9 5-9-5z"/>
  <path d="M12 2v12" stroke="#2EA043"/>
  <circle cx="12" cy="14" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point Along Path
key `ptPath` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18c6 0 3-12 9-12s3 12 9 12" stroke="#2EA043"/>
  <circle cx="12" cy="6" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point at Average of Points
key `ptAvg` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="2.4" fill="#2EA043" stroke="none"/>
  <circle cx="5" cy="6" r="1.3" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="7" r="1.3" fill="#2EA043" stroke="none"/>
  <circle cx="6" cy="19" r="1.3" fill="#2EA043" stroke="none"/>
  <circle cx="18" cy="18" r="1.3" fill="#2EA043" stroke="none"/>
</svg>
```

## 2. Sketch (contextual: only while editing a sketch)

### Sketch › Create

#### Line
key `line` · Ribbon + dropdown · shortcut `L`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 19L19 5" stroke="#2EA043"/>
  <circle cx="5" cy="19" r="1.7" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="5" r="1.7" fill="#2EA043" stroke="none"/>
</svg>
```

#### Line
key `line` · variant of Line · shortcut `L`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 19L19 5" stroke="#2EA043"/>
  <circle cx="5" cy="19" r="1.7" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="5" r="1.7" fill="#2EA043" stroke="none"/>
</svg>
```

#### Midpoint Line
key `midline` · variant of Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 18L20 6" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M12 8.5v7" stroke-dasharray="2.4 2"/>
</svg>
```

#### Rectangle
key `rect` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h18v12H3z" stroke="#2EA043"/>
  <circle cx="3" cy="6" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### 2-Point Rectangle
key `rect` · variant of Rectangle · shortcut `R`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h18v12H3z" stroke="#2EA043"/>
  <circle cx="3" cy="6" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3-Point Rectangle
key `rect3` · variant of Rectangle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 13L10 5L18 11L12 19Z" stroke="#2EA043"/>
  <circle cx="4" cy="13" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="10" cy="5" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="18" cy="11" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Center Rectangle
key `rectc` · variant of Rectangle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h18v12H3z" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="6" r="1.6" fill="#2EA043" stroke="none"/>
  <path d="M12 12L21 6" stroke-dasharray="2.4 2"/>
</svg>
```

#### Edge Center Rectangle
key `rectec` · variant of Rectangle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h18v12H3z" stroke="#2EA043"/>
  <circle cx="3" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <path d="M3 12L21 18" stroke-dasharray="2.4 2"/>
</svg>
```

#### Rounded Rectangle
key `rectr` · variant of Rectangle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 6h10a4 4 0 0 1 4 4v4a4 4 0 0 1-4 4H7a4 4 0 0 1-4-4v-4a4 4 0 0 1 4-4z" stroke="#2EA043"/>
</svg>
```

#### Circle
key `circle` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.5" fill="#2EA043" stroke="none"/>
  <path d="M12 12l6-6" stroke-dasharray="2.4 2"/>
</svg>
```

#### Center Diameter Circle
key `circle` · variant of Circle · shortcut `C`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.5" fill="#2EA043" stroke="none"/>
  <path d="M12 12l6-6" stroke-dasharray="2.4 2"/>
</svg>
```

#### 2-Point Circle
key `c2p` · variant of Circle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5" stroke="#2EA043"/>
  <circle cx="3.5" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="20.5" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <path d="M3.5 12h17" stroke-dasharray="2.4 2"/>
</svg>
```

#### 3-Point Circle
key `c3p` · variant of Circle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5" stroke="#2EA043"/>
  <circle cx="12" cy="3.5" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="4.6" cy="16.3" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="19.4" cy="16.3" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### 2-Tangent Circle
key `c2t` · variant of Circle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3v18h18"/>
  <circle cx="10" cy="14" r="7" stroke="#2EA043"/>
</svg>
```

#### 3-Tangent Circle
key `c3t` · variant of Circle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2L22 20H2Z"/>
  <circle cx="12" cy="14.1" r="5.9" stroke="#2EA043"/>
</svg>
```

#### Arc
key `arc` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18A9 9 0 0 1 21 18" stroke="#2EA043"/>
  <circle cx="3" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="9" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### 3-Point Arc
key `arc` · variant of Arc

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18A9 9 0 0 1 21 18" stroke="#2EA043"/>
  <circle cx="3" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="9" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Center Point Arc
key `arcc` · variant of Arc

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 6A12 12 0 0 1 18 18" stroke="#2EA043"/>
  <path d="M6 18V6M6 18h12" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="6" cy="18" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Tangent Arc
key `arct` · variant of Arc

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 19h8"/>
  <path d="M11 19A8 8 0 0 0 19 11" stroke="#2EA043"/>
  <circle cx="3" cy="19" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="11" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### X-Line
key `xl` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21L21 3" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="8" cy="16" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="16" cy="8" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Construction Line
key `xl` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 21L21 3" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="8" cy="16" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="16" cy="8" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Horizontal Construction Line
key `xh` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 12h20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Vertical Construction Line
key `xv` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2v20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Construction Line at Angle
key `xang` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20h18"/>
  <path d="M3 20L18 5" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M10 20a7 7 0 0 0-2.1-4.9" stroke="#2EA043"/>
</svg>
```

#### Parallel Construction Line
key `xpar` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 19L17 5"/>
  <path d="M7 21L21 7" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Perpendicular Construction Line
key `xperp` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 19h18"/>
  <path d="M12 3v16" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M12 15.5h3.5V19"/>
</svg>
```

#### Tangent through External Point
key `xtext` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="9" cy="14" r="6"/>
  <path d="M21 5L4 9" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="21" cy="5" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Tangent at Curve Point
key `xtcur` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c4-12 14-12 18 0"/>
  <path d="M3 8h18" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="12" cy="8" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Common Tangent
key `xtcom` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="6.5" cy="14" r="4"/>
  <circle cx="17.5" cy="14" r="4"/>
  <path d="M2 10h20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Angle Bisector
key `xbis` · variant of X-Line

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20h18M3 20L17 4"/>
  <path d="M3 20L21 11.8" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

**— More —**

#### Slot
key `slot` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 7h10a5 5 0 0 1 0 10H7A5 5 0 0 1 7 7z" stroke="#2EA043"/>
  <path d="M7 12h10" stroke-dasharray="2.4 2"/>
</svg>
```

#### Polygon
key `poly` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l7.8 4.5v9L12 21l-7.8-4.5v-9z" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.5" fill="#2EA043" stroke="none"/>
</svg>
```

#### Spline
key `spline` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c5-14 9 6 18-9" stroke="#2EA043"/>
  <circle cx="3" cy="17" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="11" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="21" cy="8" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Infinite Line
key `inf` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 19L19 5" stroke="#2EA043"/>
  <path d="M3 14v7h7M21 10V3h-7"/>
</svg>
```

#### 3D Sketch
key `brush` · Dropdown only · shortcut `W`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c3-11 6-11 9-4s6 4 9-6" stroke="#2EA043"/>
  <circle cx="3" cy="17" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### Point
key `pt` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M12 3v5M12 16v5M3 12h5M16 12h5"/>
</svg>
```

#### Ellipse
key `ell` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <ellipse cx="12" cy="12" rx="9.5" ry="5.5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.5" fill="#2EA043" stroke="none"/>
</svg>
```

#### Fit Spline Within Tolerance
key `fitspl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18l4-9 4 9 4-9 5 9" stroke-dasharray="2.4 2"/>
  <path d="M3 18c3-14 6 2 9-6s6 0 9 6" stroke="#2EA043"/>
</svg>
```

#### Control Point Spline with Knots
key `cpk` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c6-16 12 4 18-10" stroke="#2EA043"/>
  <path d="M3 17l5-11 8 12 5-11" stroke-dasharray="2.4 2"/>
  <circle cx="8" cy="6" r="1.4" fill="#2EA043" stroke="none"/>
  <circle cx="16" cy="18" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### Conic Curve
key `conic` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4l8 16 8-16" stroke-dasharray="2.4 2"/>
  <path d="M4 4c3 11 13 11 16 0" stroke="#2EA043"/>
</svg>
```

#### Centerline
key `cenl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20L20 4" stroke="#2EA043" stroke-dasharray="5 2 1 2"/>
</svg>
```

#### Text
key `text` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="18" text-anchor="middle" font-size="18" font-style="normal" font-family="Georgia,serif" fill="currentColor" stroke="none">T</text>
</svg>
```

#### Coordinate Crosshairs
key `cross` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20h16M4 20V4"/>
  <path d="M4 20h8M4 20V12" stroke="#2EA043"/>
  <circle cx="4" cy="20" r="1.7" fill="#2EA043" stroke="none"/>
</svg>
```

#### Divide Curve
key `divide` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c6-14 12 6 18-8" stroke="#2EA043"/>
  <path d="M8.5 8.5v5M14.5 12v5"/>
</svg>
```

#### Equation Curve
key `eqc` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3v18h18"/>
  <path d="M5 17c5-14 8 4 14-11" stroke="#2EA043"/>
</svg>
```

### Sketch › Modify

#### Trim
key `trim` · Ribbon + dropdown · shortcut `T`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M8 3v18M16 3v18M3 8h18M3 16h18"/>
  <path d="M3 8h5M16 8h5M3 16h5M16 16h5" stroke="#2EA043"/>
</svg>
```

#### Offset
key `offs` · Ribbon + dropdown · shortcut `O`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3v18h18" stroke="#2EA043"/>
  <path d="M8 8v8h8"/>
</svg>
```

#### Fillet
key `sfil` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 15v5h5" stroke-dasharray="2.4 2"/>
  <path d="M4 3v12a5 5 0 0 0 5 5h12" stroke="#2EA043"/>
</svg>
```

#### Transform
key `move` · Dropdown only · shortcut `G`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0 0) scale(1)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

#### Copy Sketch Entities
key `cpy` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 3h12v13H9z"/>
  <path d="M3 8h12v13H3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Cut Sketch Entities
key `cut` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 3l9 12M18 3l-9 12"/>
  <circle cx="6" cy="18" r="3" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="3" stroke="#2EA043"/>
</svg>
```

#### Paste Sketch Entities
key `paste` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M8 4H5v17h14V4h-3M9 2h6v4H9z"/>
  <path d="M9 11h6v6H9z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Make Group
key `grp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 2h20v20H2z" stroke-dasharray="2.4 2"/>
  <path d="M6 7h5v5H6z" stroke="#2EA043"/>
  <circle cx="15.5" cy="15.5" r="3" stroke="#2EA043"/>
</svg>
```

#### Blend Curve
key `blend` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h6M15 6h6"/>
  <path d="M9 18c6 0 0-12 6-12" stroke="#2EA043"/>
</svg>
```

#### Merge Lines
key `merge` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h9"/>
  <path d="M12 12h9" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Chamfer
key `sch` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3v11l6 6h11" stroke="#2EA043"/>
  <path d="M4 14v6h6" stroke-dasharray="2.4 2"/>
</svg>
```

#### Extend
key `ext` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h10" stroke="#2EA043"/>
  <path d="M13 12h4" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M20 4v16"/>
  <path d="M15 9l3 3-3 3" stroke="#2EA043"/>
</svg>
```

#### Break
key `brk` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h6M15 12h6" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.3" fill="#2EA043" stroke="none"/>
  <path d="M12 6v3M12 15v3" stroke-dasharray="2.4 2"/>
</svg>
```

#### Sketch Scale
key `sscl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M3 14h7v7H3zM11 13l6-6M13 7h4v4" stroke="#2EA043"/>
</svg>
```

#### Move/Copy Sketch Entities
key `move` · Dropdown only · shortcut `M`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0 0) scale(1)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

### Sketch › Pattern

#### Mirror
key `mirror` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20L9 6v14zM21 20L15 6v14z"/>
  <path d="M12 2v20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Circular Pattern
key `circ` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12.0" cy="4.0" r="1.7"/>
  <circle cx="17.7" cy="6.3" r="1.7"/>
  <circle cx="20.0" cy="12.0" r="1.7"/>
  <circle cx="17.7" cy="17.7" r="1.7"/>
  <circle cx="12.0" cy="20.0" r="1.7"/>
  <circle cx="6.3" cy="17.7" r="1.7"/>
  <circle cx="4.0" cy="12.0" r="1.7"/>
  <circle cx="6.3" cy="6.3" r="1.7"/>
  <circle cx="12" cy="12" r="1.3" fill="#2EA043" stroke="none"/>
</svg>
```

#### Rectangular Pattern
key `pat` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M3 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M10 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 3h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 10h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M17 17h4v4h-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Sketch › Constrain

#### Sketch Dimension
key `dim` · Ribbon + dropdown · shortcut `D`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6v12M21 6v12"/>
  <path d="M3 12h18M6 9l-3 3 3 3M18 9l3 3-3 3" stroke="#2EA043"/>
</svg>
```

#### Horizontal/Vertical
key `hv` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 4v16h15" stroke="#2EA043"/>
  <circle cx="5" cy="20" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Coincident
key `coin` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20L12 11M21 20L12 11" stroke="#2EA043"/>
  <circle cx="12" cy="11" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Tangent
key `tang` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20h18"/>
  <circle cx="12" cy="13" r="7" stroke="#2EA043"/>
  <circle cx="12" cy="20" r="1.5" fill="#2EA043" stroke="none"/>
</svg>
```

#### Equal
key `eq` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 9h14M5 15h14" stroke="#2EA043"/>
</svg>
```

#### Parallel
key `par` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 20L14 4M12 20L20 4" stroke="#2EA043"/>
</svg>
```

#### Perpendicular
key `perp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4v16" stroke="#2EA043"/>
  <path d="M4 20h16M12 15h4v5"/>
</svg>
```

#### Horizontal
key `horiz` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 12h16" stroke="#2EA043"/>
</svg>
```

#### Vertical
key `vert` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4v16" stroke="#2EA043"/>
</svg>
```

#### Normal/Construction
key `normc` · Dropdown only · shortcut `X`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l8-8" stroke="#2EA043"/>
  <path d="M12 12l8-8" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Sketch Constrainer
key `cons` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 8h10a4 4 0 0 1 0 8H7a4 4 0 0 1 0-8z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="17" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Make Group
key `grp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 2h20v20H2z" stroke-dasharray="2.4 2"/>
  <path d="M6 7h5v5H6z" stroke="#2EA043"/>
  <circle cx="15.5" cy="15.5" r="3" stroke="#2EA043"/>
</svg>
```

#### Fix/Unfix
key `fix` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 11h14v10H5z"/>
  <path d="M8 11V7a4 4 0 0 1 8 0v4" stroke="#2EA043"/>
  <circle cx="12" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### MidPoint
key `midp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h18" stroke="#2EA043"/>
  <path d="M12 5l4 6H8z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="12" cy="12" r="1.8" fill="#2EA043" stroke="none"/>
</svg>
```

#### Concentric
key `conc` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="4" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="9"/>
  <circle cx="12" cy="12" r="1.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Collinear
key `coll` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h7M14 12h7" stroke="#2EA043"/>
  <path d="M10 12h4" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Symmetry
key `sym` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2v20" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M3 12h6M6 9l3 3-3 3M21 12h-6M18 9l-3 3 3 3" stroke="#2EA043"/>
</svg>
```

#### Curvature
key `curv` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14c4-12 6 12 10 0s6-8 8-4" stroke="#2EA043"/>
  <path d="M8 10V5M13 14v5"/>
</svg>
```

#### Polygon
key `polyc` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l7.8 4.5v9L12 21l-7.8-4.5v-9z" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="5" stroke-dasharray="2.4 2"/>
</svg>
```

#### AutoConstrain
key `auto` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z" stroke="#2EA043"/>
</svg>
```

#### AutoConstrain from Datum
key `autod` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(4.3999999999999995 0.39999999999999947) scale(0.8)">
  <path d="M12 3l1.8 5.2L19 10l-5.2 1.8L12 17l-1.8-5.2L5 10l5.2-1.8zM19 16l.8 2.2L22 19l-2.2.8L19 22l-.8-2.2L16 19l2.2-.8z" stroke="#2EA043"/>
  </g>
  <path d="M3 21V15M3 21h6"/>
  <circle cx="3" cy="21" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

### Sketch › Reference

#### Project
key `proj` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 3h14" stroke="#2EA043"/>
  <path d="M5 3v12M19 3v12" stroke-dasharray="2.4 2"/>
  <path d="M2 18l10-3 10 3-10 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Sketch › Inspect

#### Sketch Report
key `sreport` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="10" cy="10" r="6.5" stroke="#2EA043"/>
  <path d="M15 15l6 6" stroke="#2EA043"/>
  <path d="M7.5 11.5l2-3 2 1.5"/>
</svg>
```

### Sketch › Configure

#### Parameters
key `fx` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Config Table
key `table` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

### Sketch › Exit

#### Finish Sketch
key `ok` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 12l5 5L20 6" stroke="#2EA043"/>
</svg>
```

#### Cancel
key `x` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 5l14 14M19 5L5 19" stroke="#2EA043"/>
</svg>
```

## 3. Surface

### Surface › Sketch

#### New Sketch
key `sketch` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M7 16l2.5-7 6 2.5 1.5 4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="7" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

### Surface › Forms

#### Create Form
key `form` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 10c5-8 11 3 18-3v6c-7 6-13-5-18 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M4 17l8 4 8-4"/>
</svg>
```

#### Form Pipe
key `fpipe` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l1-5L16 4l4 4L9 19z"/>
  <path d="M14 6l4 4" stroke="#2EA043"/>
  <path d="M16 8l-8 8" stroke-dasharray="2.4 2"/>
</svg>
```

#### Form Surface
key `fsurf` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l1-5L16 4l4 4L9 19z"/>
  <path d="M14 6l4 4" stroke="#2EA043"/>
  <path d="M4 20h6" stroke="#2EA043"/>
</svg>
```

#### Weld Refined Forms
key `fweld` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l1-5L16 4l4 4L9 19z"/>
  <path d="M14 6l4 4" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M15.5 18h5M18 15.5v5" stroke="#2EA043"/>
</svg>
```

#### Import Blender Forms
key `fimp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l1-5L16 4l4 4L9 19z"/>
  <path d="M14 6l4 4" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M18 15.5v5M16 18.3l2 2.2 2-2.2" stroke="#2EA043"/>
</svg>
```

#### Export Blender Forms
key `fexp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l1-5L16 4l4 4L9 19z"/>
  <path d="M14 6l4 4" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M18 20.5v-5M16 17.7l2-2.2 2 2.2" stroke="#2EA043"/>
</svg>
```

### Surface › Create

#### Surface Extrude
key `sext` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 15l8 4-8 4-8-4z" stroke-dasharray="2.4 2"/>
  <path d="M12 4l8 4-8 4-8-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M4 8v11M20 8v11" stroke-dasharray="2.4 2"/>
</svg>
```

#### Surface Revolve
key `srev` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2v20" stroke-dasharray="2.4 2"/>
  <path d="M12 5c6 0 6 14 0 14" stroke="#2EA043"/>
</svg>
```

#### Surface Sweep
key `ssweep` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18c6 0 3-11 9-11s3 11 9 11M3 14c6 0 3-11 9-11s3 11 9 11" stroke="#2EA043"/>
  <path d="M3 18v-4M21 18v-4"/>
</svg>
```

#### Surface Loft
key `sloft` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 5h10l4 14H3z"/>
  <ellipse cx="12" cy="5" rx="5" ry="1.8" stroke="#2EA043"/>
  <path d="M3 19a9 3 0 0 0 18 0"/>
</svg>
```

#### Thicken
key `thicken` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 12l8-4 8 4-8 4z"/>
  <path d="M4 12v3l8 4 8-4v-3"/>
  <path d="M12 1v4M10 3l2-2 2 2M12 23v-4M10 21l2 2 2-2" stroke="#2EA043"/>
</svg>
```

#### Boundary Surface
key `bsurf` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7c6-4 12 4 18 0v10c-6 4-12-4-18 0z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Patch
key `patch` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M7 9.5l5 2.8 5-2.8" stroke-dasharray="2.4 2"/>
</svg>
```

#### Offset Surface
key `pOff` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 11l8 4.5-8 4.5-8-4.5z" stroke-dasharray="2.4 2"/>
  <path d="M12 3l8 4.5-8 4.5-8-4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Midsurface
key `midsurf` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4-8 4-8-4z"/>
  <path d="M12 9l8 4-8 4-8-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M12 15l8 4-8 4-8-4z"/>
</svg>
```

#### Ruled Surface
key `ruled` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4h4v14H4z"/>
  <path d="M8 8l12 5v6L8 18z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Blend Surface
key `blends` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 5h5c6 0 2 12 8 12h5v3h-5C10 20 14 8 8 8H3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Surface › Edit

#### Trim
key `trim` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M8 3v18M16 3v18M3 8h18M3 16h18"/>
  <path d="M3 8h5M16 8h5M3 16h5M16 16h5" stroke="#2EA043"/>
</svg>
```

#### Untrim
key `untrim` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z"/>
  <circle cx="12" cy="9" r="2.2" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Extend
key `ext` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12h10" stroke="#2EA043"/>
  <path d="M13 12h4" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M20 4v16"/>
  <path d="M15 9l3 3-3 3" stroke="#2EA043"/>
</svg>
```

#### Stitch
key `stitch` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 8l6-3 6 3-6 3z"/>
  <path d="M9 11l6-3 6 3-6 3z"/>
  <path d="M9 11l6-3" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Split Body
key `splitbody` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M2 11l10 5 10-5-10-5z" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Unstitch
key `unstitch` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 7l6-3 6 3-6 3z"/>
  <path d="M10 15l6-3 6 3-6 3z"/>
</svg>
```

#### Reverse Normal
key `revn` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12l9-4 9 4-9 4z"/>
  <path d="M12 1v22M9 4l3-3 3 3M9 20l3 3 3-3" stroke="#2EA043"/>
</svg>
```

#### Fair Surface
key `cpk` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17c6-16 12 4 18-10" stroke="#2EA043"/>
  <path d="M3 17l5-11 8 12 5-11" stroke-dasharray="2.4 2"/>
  <circle cx="8" cy="6" r="1.4" fill="#2EA043" stroke="none"/>
  <circle cx="16" cy="18" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

#### Surface Fillet
key `fillet` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4H20V12" stroke-dasharray="2.4 2"/>
  <path d="M4 4H8A12 12 0 0 1 20 16V20H4z" fill="#2EA043" fill-opacity=".16" stroke-width="2"/>
  <path d="M8 4A12 12 0 0 1 20 16" stroke="#2EA043" stroke-width="2.5"/>
</svg>
```

#### Surface Chamfer
key `chamfer` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M14 4H20V10" stroke-dasharray="2.4 2"/>
  <path d="M4 4H10L20 14V20H4z" fill="#2EA043" fill-opacity=".16" stroke-width="2"/>
  <path d="M10 4L20 14" stroke="#2EA043" stroke-width="2.5"/>
</svg>
```

#### Match Surface
key `match` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 10l5-2.5 5 2.5-5 2.5z"/>
  <path d="M12 14l5-2.5 5 2.5-5 2.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Morph
key `morph` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 19h18"/>
  <path d="M3 19c3-14 15-14 18 0" stroke="#2EA043"/>
</svg>
```

### Surface › Mesh

#### Reduce Mesh
key `reduce` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9M12 3L8 14M12 3l4 11M4 16.5L8 14l4 7M20 16.5L16 14l-4 7"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M15.5 18h5" stroke="#2EA043"/>
</svg>
```

#### Convert Mesh
key `convm` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3 6) scale(0.75)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M12 1v6M9.5 4.5L12 7l2.5-2.5" stroke="#2EA043"/>
</svg>
```

#### Section Stack
key `sstack` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 4v16M12 4v16M17 4v16"/>
  <path d="M3 12h18" stroke="#2EA043"/>
</svg>
```

#### Insert Mesh
key `insm` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3 6) scale(0.75)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9M12 3L8 14M12 3l4 11M4 16.5L8 14l4 7M20 16.5L16 14l-4 7"/>
  </g>
  <path d="M12 1v6M9.5 4.5L12 7l2.5-2.5" stroke="#2EA043"/>
</svg>
```

#### Save As Mesh
key `savem` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3 6) scale(0.75)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9M12 3L8 14M12 3l4 11M4 16.5L8 14l4 7M20 16.5L16 14l-4 7"/>
  </g>
  <path d="M12 8V2M9.5 4.5L12 2l2.5 2.5" stroke="#2EA043"/>
</svg>
```

## 4. Assemble

### Assemble › Components

#### New Component
key `newcomp` · Ribbon + dropdown · shortcut `N`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1 10) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(11 10) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(6 2) scale(0.5)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
</svg>
```

#### Create Components from Bodies
key `frombod` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.39999999999999947 0.39999999999999947) scale(0.55)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(10.399999999999999 10.399999999999999) scale(0.55)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
</svg>
```

#### Insert Design
key `insdes` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.6000000000000005 6.6000000000000005) scale(0.7)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M13 3a8 8 0 0 1 8 8M18 9l3 2 2-3" stroke="#2EA043"/>
</svg>
```

#### Standard Parts
key `stdparts` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 4h4v16H5zM10 4h4v16h-4z"/>
  <path d="M15.5 5l4-1 3 15-4 1z" stroke="#2EA043"/>
</svg>
```

### Assemble › Joints

#### Joint
key `joint` · Ribbon + dropdown · shortcut `J`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1 1) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(11 11) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <circle cx="12" cy="12" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### As-Built Joint
key `asbuilt` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.3999999999999995 5.3999999999999995) scale(0.55)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(9.399999999999999 5.3999999999999995) scale(0.55)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <circle cx="12" cy="12" r="2.5" stroke="#2EA043"/>
</svg>
```

#### Joint Origin
key `jorigin` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 12V3M12 12l8 4M12 12L4 16M10 5l2-2 2 2M17 12l3 4-4 1M7 12l-3 4 4 1" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="2.5" fill="#2EA043" stroke="none"/>
</svg>
```

#### Rigid Group
key `rigid` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3.1000000000000005 6.6000000000000005) scale(0.45)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(10.100000000000001 6.6000000000000005) scale(0.45)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <circle cx="12" cy="12" r="10.5" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

#### Constrain
key `constr` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h7v16H3zM14 4h7v16h-7z"/>
  <path d="M10 12h4" stroke="#2EA043"/>
</svg>
```

#### Joint Limits
key `jlim` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 5H4v14h3M17 5h3v14h-3" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Gear
key `gears` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(-0.1999999999999993 -0.1999999999999993) scale(0.6)">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  </g>
  <g transform="translate(9.8 9.8) scale(0.6)">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  </g>
</svg>
```

#### Rack and Pinion
key `rack` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(2.3999999999999995 1.3999999999999995) scale(0.55)">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  </g>
  <path d="M2 21h20v-3H2z"/>
  <path d="M4 18v-2M8 18v-2M12 18v-2M16 18v-2M20 18v-2" stroke="#2EA043"/>
</svg>
```

#### Screw
key `screw` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M8 3h8v18H8z"/>
  <path d="M8 7l8 2M8 11l8 2M8 15l8 2" stroke="#2EA043"/>
</svg>
```

#### Cam
key `cam` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4c5 0 8 4 8 8 0 5-5 8-8 8-5 0-7-6-5-9 2-3 1-7 5-7z" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <path d="M12 1v3"/>
</svg>
```

#### Reach Point
key `reach` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 20l7-8 6 2 3-9" stroke="#2EA043"/>
  <circle cx="4" cy="20" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="11" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="17" cy="14" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="20" cy="5" r="2" stroke="#2EA043"/>
</svg>
```

### Assemble › Position

#### Move Occurrence
key `move` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0 0) scale(1)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

#### Ground
key `ground` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M9 3h6l-1 6 3 3H7l3-3z" stroke="#2EA043"/>
  <path d="M12 12v9M5 21h14"/>
</svg>
```

#### Capture Position
key `capture` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(6 6) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M3 8V3h5M16 3h5v5M21 16v5h-5M8 21H3v-5" stroke="#2EA043"/>
</svg>
```

#### Revert Position
key `revert` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(6 6) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M3 8V3h5M16 3h5v5M21 16v5h-5M8 21H3v-5" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

### Assemble › Motion

#### Drive Joints
key `drive` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 12a8 8 0 1 1-3-6.2M17 2v4h-4" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Motion Link
key `mlink` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="6" cy="18" r="3"/>
  <circle cx="18" cy="6" r="3"/>
  <path d="M8 16l8-8" stroke="#2EA043"/>
</svg>
```

#### Motion Study
key `mstudy` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M10 8l6 4-6 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Motion Trace
key `mtrace` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4a8 8 0 1 0 8 8" stroke="#2EA043"/>
  <path d="M20 12a8 8 0 0 0-3-6" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <circle cx="20" cy="12" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Exploded View
key `explode` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2l7 3-7 3-7-3zM12 9l7 3-7 3-7-3zM12 16l7 3-7 3-7-3z"/>
  <path d="M12 8v1M12 15v1" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

### Assemble › Contact

#### Contact Sets
key `cset` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h8v12H3zM13 6h8v12h-8z"/>
  <path d="M11 12h2" stroke="#2EA043"/>
</svg>
```

#### Contact
key `contact` · Ribbon only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20l6-14 4 2-6 14zM21 20l-6-14-4 2 6 14z"/>
</svg>
```

## 5. Insert

### Insert › Files

#### Insert STEP
key `step` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 2h9l5 5v15H6zM15 2v5h5"/>
  <g transform="translate(8.2 9.2) scale(0.4)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M18 15.5v5M16 18.3l2 2.2 2-2.2" stroke="#2EA043"/>
</svg>
```

#### Insert Mesh
key `insm` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3 6) scale(0.75)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9M12 3L8 14M12 3l4 11M4 16.5L8 14l4 7M20 16.5L16 14l-4 7"/>
  </g>
  <path d="M12 1v6M9.5 4.5L12 7l2.5-2.5" stroke="#2EA043"/>
</svg>
```

#### Insert Point Cloud
key `pcloud` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="5" cy="6" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="11" cy="4" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="17" cy="7" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="8" cy="11" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="14" cy="12" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="20" cy="13" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="5" cy="16" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="11" cy="18" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="17" cy="19" r="1.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Insert Design
key `insdes` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.6000000000000005 6.6000000000000005) scale(0.7)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M13 3a8 8 0 0 1 8 8M18 9l3 2 2-3" stroke="#2EA043"/>
</svg>
```

#### Save As Mesh
key `savem` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3 6) scale(0.75)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9zM4 7.5l8 4.5 8-4.5M12 12v9M12 3L8 14M12 3l4 11M4 16.5L8 14l4 7M20 16.5L16 14l-4 7"/>
  </g>
  <path d="M12 8V2M9.5 4.5L12 2l2.5 2.5" stroke="#2EA043"/>
</svg>
```

#### Send to Slicer
key `slicer` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3h16v5H4z"/>
  <path d="M9 8l3 6 3-6" stroke="#2EA043"/>
  <path d="M3 21h18"/>
</svg>
```

#### Insert PCB
key `pcb` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M6 8h5v4h7M6 16h4M14 8h4" stroke="#2EA043"/>
  <circle cx="6" cy="8" r="1.2" fill="#2EA043" stroke="none"/>
  <circle cx="18" cy="12" r="1.2" fill="#2EA043" stroke="none"/>
</svg>
```

### Insert › Images

#### Canvas
key `canvas` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 17l5-5 4 4 3-3 6 6" stroke="#2EA043"/>
  <circle cx="16" cy="9" r="1.8" stroke="#2EA043"/>
</svg>
```

#### Decal
key `decal` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 8c6-3 12-3 18 0v9c-6-3-12-3-18 0z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Edit Canvas
key `ecanvas` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 17l5-5 4 4 3-3 6 6" stroke="#2EA043"/>
  <circle cx="16" cy="9" r="1.8" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M16 20l.5-2 3-3 1.5 1.5-3 3z" stroke="#2EA043"/>
</svg>
```

### Insert › 3D

#### Insert DXF
key `dxf` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 2h9l5 5v15H6zM15 2v5h5"/>
  <path d="M9 12h6v5H9z" stroke="#2EA043"/>
</svg>
```

#### Insert SVG
key `svgi` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 2h9l5 5v15H6zM15 2v5h5"/>
  <path d="M9 18c0-6 6-1 6-6" stroke="#2EA043"/>
</svg>
```

#### Insert Airfoil
key `airfoil` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 13c4-6 11-6 18-1-6 4-14 4-18 1z" stroke="#2EA043"/>
</svg>
```

### Insert › Library

#### Insert Fastener
key `bolt` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M7 3h10v4H7zM9 7v14h6V7"/>
  <path d="M9 11h6M9 15h6M9 19h6" stroke="#2EA043"/>
</svg>
```

#### Standard Parts
key `stdparts` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 4h4v16H5zM10 4h4v16h-4z"/>
  <path d="M15.5 5l4-1 3 15-4 1z" stroke="#2EA043"/>
</svg>
```

#### Change Part Size
key `chsize` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(4.800000000000001 4.800000000000001) scale(0.6)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M14 14l7 7M17 21h4v-4" stroke="#2EA043"/>
</svg>
```

#### Insert Gear
key `gears` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(-0.1999999999999993 -0.1999999999999993) scale(0.6)">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  </g>
  <g transform="translate(9.8 9.8) scale(0.6)">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  </g>
</svg>
```

#### Insert Part
key `part` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l7.8 4.5v9L12 21l-7.8-4.5v-9z"/>
  <circle cx="12" cy="12" r="3.5" stroke="#2EA043"/>
</svg>
```

#### Edit Gear
key `egear` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M16 20l.5-2 3-3 1.5 1.5-3 3z" stroke="#2EA043"/>
</svg>
```

#### Insert Pulley
key `pulley` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <circle cx="12" cy="12" r="5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.5" fill="#2EA043" stroke="none"/>
</svg>
```

#### Insert Part From Ordering Code
key `ocode` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(3.6000000000000005 0.6000000000000005) scale(0.7)">
  <path d="M12 3l7.8 4.5v9L12 21l-7.8-4.5v-9z"/>
  <circle cx="12" cy="12" r="3.5" stroke="#2EA043"/>
  </g>
  <path d="M4 20v-3M7 20v-3M9 20v-3M13 20v-3M15 20v-3M18 20v-3M20 20v-3"/>
</svg>
```

### Insert › Links

#### Update Links
key `upl` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 12a8 8 0 0 0-14-5M4 4v4h4M4 12a8 8 0 0 0 14 5M20 20v-4h-4" stroke="#2EA043"/>
  <path d="M10 12h4"/>
</svg>
```

#### Break Link
key `brl` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M10 14l-3 3a3.5 3.5 0 0 1-5-5l3-3a3.5 3.5 0 0 1 5 0M14 10l3-3a3.5 3.5 0 0 1 5 5l-3 3a3.5 3.5 0 0 1-5 0"/>
  <path d="M18 3v2M21 6h-2M6 21v-2M3 18h2" stroke="#2EA043"/>
</svg>
```

## 6. Inspect

### Inspect › Measure

#### Measure
key `measure` · Ribbon + dropdown · shortcut `I`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17L17 3l4 4L7 21z"/>
  <path d="M7 13l2 2M10 10l2 2M13 7l2 2" stroke="#2EA043"/>
</svg>
```

#### Add Note
key `note` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4h16v12l-4 4H4zM16 20v-4h4"/>
  <path d="M8 9h8M8 13h5" stroke="#2EA043"/>
</svg>
```

#### Center of Mass
key `mass` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <circle cx="12" cy="12" r="3" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M12 8v8M8 12h8" stroke="#2EA043"/>
</svg>
```

#### Component Physical Properties
key `measure` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 17L17 3l4 4L7 21z"/>
  <path d="M7 13l2 2M10 10l2 2M13 7l2 2" stroke="#2EA043"/>
</svg>
```

### Inspect › Section

#### Section Analysis
key `section` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <circle cx="8" cy="14" r="2.8" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M12 12l8-4.5" stroke="#2EA043" stroke-dasharray="2.4 2"/>
</svg>
```

### Inspect › Check

#### Interference
key `interf` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.1999999999999993 1.1999999999999993) scale(0.65)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(8.2 7.199999999999999) scale(0.65)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M9 12l3-3M10 15l5-5M13 15l2-2" stroke="#2EA043"/>
</svg>
```

#### Draft Analysis
key `draftan` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3v18M20 3v18"/>
  <path d="M8 21l2-18h4l2 18z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Accessibility Analysis
key `access` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 2v10M9 9l3 3 3-3" stroke="#2EA043"/>
  <path d="M3 21v-4h6v-4h6v4h6v4z"/>
</svg>
```

#### Check Contact
key `contact` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20l6-14 4 2-6 14zM21 20l-6-14-4 2 6 14z"/>
</svg>
```

#### Overhang Analysis
key `overh` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 3h6v12h10v6H4z"/>
  <path d="M10 15h10" stroke="#2EA043"/>
</svg>
```

#### Compare Bodies
key `compare` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="9" cy="12" r="7"/>
  <circle cx="15" cy="12" r="7" stroke="#2EA043"/>
</svg>
```

#### Socket Reach
key `socket` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h10v10H3z"/>
  <path d="M11 10h10v10H11z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Thickness Analysis
key `thick` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M7 7l10 10M17 7L7 17" stroke="#2EA043"/>
</svg>
```

#### Bill of Materials
key `bom` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3zM3 9h18"/>
  <path d="M6 12h2M10 12h8M6 16h2M10 16h8" stroke="#2EA043"/>
</svg>
```

#### Component Colors
key `ccolors` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M12 3v18M3 12h18"/>
  <path d="M12 12V3a9 9 0 0 1 9 9z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Inspect › Surface Quality

#### Zebra Analysis
key `zebra` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M4.5 7h15M3.1 11h17.8M3.1 15h17.8M6.3 19h11.4" stroke="#2EA043"/>
</svg>
```

#### Curvature Map Analysis
key `cmap` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <circle cx="9" cy="9" r="3" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="9" cy="9" r="6" stroke-dasharray="2.4 2"/>
</svg>
```

#### Curvature Comb Analysis
key `comb` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18c0-9 9-14 18-12" stroke="#2EA043"/>
  <path d="M5 15l-3-2M8 10L6 6M13 7l-1-4M18 6.5l1-3.5"/>
</svg>
```

#### Isocurve Analysis
key `iso` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <ellipse cx="12" cy="12" rx="4" ry="9"/>
  <path d="M3 12h18M5 7h14M5 17h14"/>
</svg>
```

#### Control Net Analysis
key `cps3d` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 18l5-12h6l5 12" stroke-dasharray="2.4 2"/>
  <path d="M4 18c3-14 13-14 16 0" stroke="#2EA043"/>
</svg>
```

#### Minimum Radius Analysis
key `minr` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 4v8a8 8 0 0 0 8 8h8M9 4v5a5 5 0 0 0 5 5h6"/>
  <ellipse cx="6.5" cy="4" rx="2.5" ry="1.2"/>
  <ellipse cx="20" cy="17" rx="1" ry="3"/>
  <circle cx="8" cy="16" r="2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Environment Map Analysis
key `env` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M3 12h18"/>
  <path d="M6 8c3 2 9 2 12 0" stroke="#2EA043"/>
</svg>
```

#### Continuity Analysis
key `match` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 10l5-2.5 5 2.5-5 2.5z"/>
  <path d="M12 14l5-2.5 5 2.5-5 2.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Inspect › History

#### Play History
key `play` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.1999999999999997 1.1999999999999997) scale(0.9)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M10 12l5 3-5 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Feature Dependents
key `deps` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="5" cy="5" r="2" fill="#2EA043" stroke="none"/>
  <circle cx="5" cy="19" r="2" fill="#2EA043" stroke="none"/>
  <circle cx="19" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M7 6l10 5M7 18l10-5" stroke="#2EA043"/>
</svg>
```

#### Inspect Design
key `mag` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="10" cy="10" r="6.5" stroke="#2EA043"/>
  <path d="M15 15l6 6" stroke="#2EA043"/>
</svg>
```

## 7. Manage

### Manage › Parameters

#### Change Parameters
key `fx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Parameter Graph
key `pgraph` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="5" r="2.2" stroke="#2EA043"/>
  <circle cx="5" cy="19" r="2.2"/>
  <circle cx="19" cy="19" r="2.2"/>
  <circle cx="12" cy="12" r="2.2"/>
  <path d="M12 7v3M10.5 13.5L6 17M13.5 13.5L18 17"/>
</svg>
```

#### Move Parameter
key `mvp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h12M3 12h12M3 18h12"/>
  <path d="M19 4v16M16.5 7L19 4l2.5 3M16.5 17L19 20l2.5-3" stroke="#2EA043"/>
</svg>
```

#### Import Parameters
key `impp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14v7h18v-7"/>
  <path d="M12 2v11M9 10l3 3 3-3" stroke="#2EA043"/>
</svg>
```

#### Export Parameters
key `expp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14v7h18v-7"/>
  <path d="M12 13V2M9 5l3-3 3 3" stroke="#2EA043"/>
</svg>
```

### Manage › Configurations

#### Display Configuration Table
key `table` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

#### Configure
key `fx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Configuration Rules
key `rules` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="5" cy="6" r="1.3" fill="#2EA043" stroke="none"/>
  <circle cx="5" cy="12" r="1.3" fill="#2EA043" stroke="none"/>
  <circle cx="5" cy="18" r="1.3" fill="#2EA043" stroke="none"/>
  <path d="M9 6h12M9 12h12M9 18h12" stroke="#2EA043"/>
</svg>
```

#### Preview Configuration
key `eye` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M2 12s4-7 10-7 10 7 10 7-4 7-10 7S2 12 2 12z" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="3"/>
  <circle cx="12" cy="12" r="1.2" fill="#2EA043" stroke="none"/>
</svg>
```

### Manage › Materials

#### Physical Material
key `mat` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="9"/>
  <path d="M7 10a6 6 0 0 1 5-4" stroke="#2EA043"/>
</svg>
```

#### Appearance
key `appear` · Ribbon + dropdown · shortcut `A`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3c4 5 7 8 7 12a7 7 0 0 1-14 0c0-4 3-7 7-12z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Validate Physical Material Data
key `matok` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.30000000000000027 0.30000000000000027) scale(0.85)">
  <circle cx="12" cy="12" r="9"/>
  <path d="M7 10a6 6 0 0 1 5-4" stroke="#2EA043"/>
  </g>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M15.5 18l2 2 3-4" stroke="#2EA043"/>
</svg>
```

#### Inspect Local Library
key `lsrch` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.30000000000000027 0.30000000000000027) scale(0.85)">
  <circle cx="12" cy="12" r="9"/>
  <path d="M7 10a6 6 0 0 1 5-4" stroke="#2EA043"/>
  </g>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M17 17a1.8 1.8 0 1 0 .01 0M18.5 19l2 2" stroke="#2EA043"/>
</svg>
```

#### Export Design Library
key `libup` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.8000000000000003 3.8000000000000003) scale(0.85)">
  <path d="M5 4h4v16H5zM10 4h4v16h-4z"/>
  <path d="M15.5 5l4-1 3 15-4 1z" stroke="#2EA043"/>
  </g>
  <path d="M12 8V2M9.5 4.5L12 2l2.5 2.5" stroke="#2EA043"/>
</svg>
```

#### Apply Local Library Entry
key `libdn` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0.8000000000000003 3.8000000000000003) scale(0.85)">
  <path d="M5 4h4v16H5zM10 4h4v16h-4z"/>
  <path d="M15.5 5l4-1 3 15-4 1z" stroke="#2EA043"/>
  </g>
  <path d="M12 1v6M9.5 4.5L12 7l2.5-2.5" stroke="#2EA043"/>
</svg>
```

### Manage › Rules

#### Sheet Metal Rules
key `srules` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12l9-4 9 4-9 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M5 19h14M7 17v4M12 17v4M17 17v4" stroke="#2EA043"/>
</svg>
```

#### Manage Plastic Rules
key `prules` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M12 3l8 4.5-8 4.5-8-4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Assign Plastic Rule
key `arule` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M15.5 18l2 2 3-4" stroke="#2EA043"/>
</svg>
```

### Manage › Design

#### Change Design Units
key `gear` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="5.5"/>
  <circle cx="12" cy="12" r="2" stroke="#2EA043"/>
  <path d="M12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M18.7 5.3l-2.1 2.1M7.4 16.6l-2.1 2.1"/>
</svg>
```

#### Compute All
key `refresh` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 12a8 8 0 0 1-14 5M4 12a8 8 0 0 1 14-5M4 20v-4h4M20 4v4h-4" stroke="#2EA043"/>
</svg>
```

#### Checkpoint
key `flag` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 3v18"/>
  <path d="M6 4h12l-3 4 3 4H6z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Restore Checkpoint
key `rcp` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="8.5"/>
  <circle cx="12" cy="12" r="3" fill="#2EA043" stroke="none"/>
</svg>
```

## 8. View

### View › Views

#### Restore Named View
key `camera` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7h4l2-3h6l2 3h4v13H3z"/>
  <circle cx="12" cy="13.5" r="4" stroke="#2EA043"/>
</svg>
```

#### New Named View
key `newview` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7h4l2-3h6l2 3h4v13H3z"/>
  <circle cx="12" cy="13.5" r="4" stroke="#2EA043"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M18 15.5v5M15.5 18h5" stroke="#2EA043"/>
</svg>
```

#### Rename Named View
key `rename` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 7h18v10H3z"/>
  <path d="M12 9v6M10 9h4M10 15h4" stroke="#2EA043"/>
</svg>
```

#### Delete Named View
key `trash` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 6h16M9 6V3h6v3M6 6l1 15h10l1-15M10 10v7M14 10v7"/>
</svg>
```

#### List Named Views
key `list` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 6h16M4 12h16M4 18h16"/>
</svg>
```

#### Navigate View
key `orbit` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 12a8 8 0 1 1-4-7M17 1v5h-5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Fit
key `fit` · Dropdown only · shortcut `End`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 9V3h6M15 3h6v6M21 15v6h-6M9 21H3v-6" stroke="#2EA043"/>
</svg>
```

#### Home View
key `home` · Dropdown only · shortcut `Home`

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 11l9-8 9 8M5 10v11h5v-6h4v6h5V10" stroke="#2EA043"/>
</svg>
```

#### Navigation Tool
key `orbit` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M20 12a8 8 0 1 1-4-7M17 1v5h-5" stroke="#2EA043"/>
  <circle cx="12" cy="12" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Continuous Orbit
key `corbit` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="6"/>
  <ellipse cx="12" cy="12" rx="10.5" ry="4" stroke="#2EA043"/>
</svg>
```

#### Visual Style
key `vstyle` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  <path d="M4 7.5l8 4.5v9l-8-4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Grid
key `vgrid` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(6 2) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M3 17l9-5 9 5-9 5zM7.5 14.5l9 5M16.5 14.5l-9 5"/>
</svg>
```

#### Ground Shadow
key `shadow` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(4.800000000000001 1.8000000000000007) scale(0.6)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <ellipse cx="12" cy="20" rx="8" ry="2.2" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Navigation Bar
key `move` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(0 0) scale(1)" stroke="#2EA043">
  <path d="M12 3v18M3 12h18M9 6l3-3 3 3M9 18l3 3 3-3M6 9l-3 3 3 3M18 9l3 3-3 3"/>
  </g>
</svg>
```

#### Browser Tree
key `tree` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 5h6M8 10h6M8 15h6M12 20h8" stroke="#2EA043"/>
  <path d="M4 5v10h4M8 10v10h4"/>
</svg>
```

#### History Timeline
key `tline` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 10h4v5H3zM9 10h4v5H9zM15 10h4v5h-4z"/>
  <path d="M3 19h18" stroke="#2EA043"/>
</svg>
```

#### Ribbon Tabs Only
key `chev` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 9l6 6 6-6" stroke="#2EA043"/>
</svg>
```

### View › Select

#### Select
key `—` · Select menu

_No SVG defined in the source._

**— Selection Filter —**

#### Select bodies (a face picks its body)
key `box` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
</svg>
```

#### Select components (a face picks its component)
key `newcomp` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1 10) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(11 10) scale(0.5)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <g transform="translate(6 2) scale(0.5)" stroke="#2EA043">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
</svg>
```

#### Faces
key `fFace` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 9l8-4 8 4-8 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Edges
key `fEdge` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M4 19L20 5" stroke="#2EA043"/>
</svg>
```

#### Vertices
key `fVert` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="3" fill="#2EA043" stroke="none"/>
</svg>
```

#### Sketch geometry and profiles
key `fSkG` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M5 5h14v14H5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Sketch curves
key `fSkC` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14c4-10 7 8 18-4" stroke="#2EA043"/>
</svg>
```

#### Sketch points
key `pt` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <circle cx="12" cy="12" r="2.2" fill="#2EA043" stroke="none"/>
  <path d="M12 3v5M12 16v5M3 12h5M16 12h5"/>
</svg>
```

#### Sketch dimensions
key `dim` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6v12M21 6v12"/>
  <path d="M3 12h18M6 9l-3 3 3 3M18 9l3 3-3 3" stroke="#2EA043"/>
</svg>
```

#### Sketch constraints
key `coin` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20L12 11M21 20L12 11" stroke="#2EA043"/>
  <circle cx="12" cy="11" r="2.2" fill="#2EA043" stroke="none"/>
</svg>
```

#### Lasso (drag a freehand loop: takes what is wholly inside)
key `lasso` · Ribbon + dropdown · toggle

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4c5 0 9 2 9 5s-4 5-9 5c-1 0-2 0-3-1 0 3 2 5 4 6" stroke="#2EA043"/>
</svg>
```

## 9. Sheet Metal

### Sheet Metal › Sketch

#### New Sketch
key `sketch` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M7 16l2.5-7 6 2.5 1.5 4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="7" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

### Sheet Metal › Create

#### Flange
key `flange` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 21l9-4-9-4-9 4z"/>
  <path d="M3 17V9l9 4v8z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Path Flange
key `ssweep` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18c6 0 3-11 9-11s3 11 9 11M3 14c6 0 3-11 9-11s3 11 9 11" stroke="#2EA043"/>
  <path d="M3 18v-4M21 18v-4"/>
</svg>
```

#### Hem
key `hem` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 8h13a4 4 0 0 1 0 8H6" stroke="#2EA043"/>
  <path d="M3 11h13a1 1 0 0 1 0 2H6"/>
</svg>
```

#### Fold
key `fold` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h9l8-9" stroke="#2EA043"/>
  <path d="M3 21h9l8-9"/>
</svg>
```

#### Tab
key `smtab` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14h18v6H3z"/>
  <path d="M8 14V8h8v6" stroke="#2EA043"/>
</svg>
```

#### Perforate
key `perf` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6h18v12H3z"/>
  <circle cx="7" cy="10" r="1.3" stroke="#2EA043"/>
  <circle cx="12" cy="10" r="1.3" stroke="#2EA043"/>
  <circle cx="17" cy="10" r="1.3" stroke="#2EA043"/>
  <circle cx="9.5" cy="14" r="1.3" stroke="#2EA043"/>
  <circle cx="14.5" cy="14" r="1.3" stroke="#2EA043"/>
</svg>
```

#### Press-in Hardware
key `pressin` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 14h18v4H3z"/>
  <path d="M9 14V6h6v8M7 6h10" stroke="#2EA043"/>
</svg>
```

#### Jog
key `jog` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 8h8v8h10" stroke="#2EA043"/>
  <path d="M3 11h5v8h13"/>
</svg>
```

#### Convert to Sheet Metal
key `sheetc` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <g transform="translate(1.3999999999999995 1.3999999999999995) scale(0.55)">
  <path d="M12 3l8 4.5v9L12 21l-8-4.5v-9z"/>
  <path d="M4 7.5l8 4.5 8-4.5M12 12v9"/>
  </g>
  <path d="M13 11h4M15 9l2 2-2 2" stroke="#2EA043"/>
  <path d="M10 20l6-3 6 3-6 3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Recognize Sheet Metal
key `recog` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h9l8-9" stroke="#2EA043"/>
  <path d="M3 21h9l8-9"/>
  <circle cx="18" cy="18" r="5" fill="#F6F8FA" stroke="none"/>
  <path d="M15.5 18l2 2 3-4" stroke="#2EA043"/>
</svg>
```

### Sheet Metal › Flat

#### Unfold
key `unfold` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h9" stroke="#2EA043"/>
  <path d="M12 18l6-10" stroke="#2EA043" stroke-dasharray="2.4 2"/>
  <path d="M15 21h6M19 19l2 2-2 2" stroke="#2EA043"/>
</svg>
```

#### Refold
key `refold` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 18h9M12 18l6-10" stroke="#2EA043"/>
  <path d="M21 21h-6M17 19l-2 2 2 2" stroke="#2EA043"/>
</svg>
```

#### Create Flat Pattern
key `flat` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M7.5 7.5L16.5 12.5" stroke-dasharray="2.4 2"/>
</svg>
```

#### Corner Join
key `cjoin` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 6l9 4v11l-9-4zM21 6l-9 4v11l9-4z"/>
  <path d="M12 10v11" stroke="#2EA043"/>
</svg>
```

### Sheet Metal › Output

#### Export Flat Pattern as DXF
key `dxfx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M6 2h9l5 5v15H6zM15 2v5h5"/>
  <path d="M9 12h6v5H9z" stroke="#2EA043"/>
</svg>
```

#### Export Bend Table
key `table` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

### Sheet Metal › Rules

#### Sheet Metal Rules
key `srules` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12l9-4 9 4-9 4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <path d="M5 19h14M7 17v4M12 17v4M17 17v4" stroke="#2EA043"/>
</svg>
```

### Sheet Metal › Configure

#### Change Parameters
key `fx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Display Configuration Table
key `table` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

#### Configure
key `fx` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

## 10. Weldments

### Weldments › Sketch

#### New Sketch
key `sketch` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 3h18v18H3z" stroke-dasharray="2.4 2"/>
  <path d="M7 16l2.5-7 6 2.5 1.5 4.5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
  <circle cx="7" cy="16" r="1.4" fill="#2EA043" stroke="none"/>
</svg>
```

### Weldments › Create

#### Frame Member
key `tube` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 15l9-11 5 4-9 11z"/>
  <path d="M12 4l5 4" stroke="#2EA043"/>
</svg>
```

#### Weld
key `weldb` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 12l9 4v6l-9-4zM21 12l-9 4v6l9-4z"/>
  <path d="M3 12q2.2 2 4.5 3t4.5 1 4.5-1 4.5-3" stroke="#2EA043"/>
</svg>
```

#### End Cap
key `endcap` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 15l9-11 5 4-9 11z"/>
  <path d="M12 4l5 4" stroke="#2EA043"/>
  <path d="M13 6l5 4-3 3-5-4z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

#### Mounting Plate
key `plate` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M12 4l9 5-9 5-9-5z"/>
  <circle cx="12" cy="7" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="17" cy="10" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="12" cy="13" r="1.6" fill="#2EA043" stroke="none"/>
  <circle cx="7" cy="10" r="1.6" fill="#2EA043" stroke="none"/>
</svg>
```

#### Endplate Connector
key `endpl` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 15l9-11 5 4-9 11z"/>
  <path d="M12 4l5 4" stroke="#2EA043"/>
  <path d="M17 4v8" stroke="#2EA043"/>
</svg>
```

#### Gusset
key `rib` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 20h18M3 20V4"/>
  <path d="M3 8l12 12H3z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Weldments › Modify

#### Rotate Member
key `rotm` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 15l9-11 5 4-9 11z"/>
  <path d="M12 4l5 4" stroke="#2EA043"/>
  <path d="M14 20a6 6 0 0 0 7-6M19 12l2 2 2-2" stroke="#2EA043"/>
</svg>
```

#### Trim/Extend
key `trimx` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 9h18v5H3z"/>
  <path d="M10 3h5v18h-5z" stroke="#2EA043" fill="#2EA043" fill-opacity=".16"/>
</svg>
```

### Weldments › Configure

#### Change Parameters
key `fx` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

#### Display Configuration Table
key `table` · Ribbon + dropdown

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <path d="M3 4h18v16H3z"/>
  <path d="M3 9.3h18M3 14.7h18M9 4v16M15 4v16" stroke="#2EA043"/>
</svg>
```

#### Configure
key `fx` · Dropdown only

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5" stroke-linecap="round" stroke-linejoin="round">
  <text x="12" y="16" text-anchor="middle" font-size="12" font-style="italic" font-family="Georgia,serif" fill="currentColor" stroke="none">f(x)</text>
</svg>
```

## Appendix: viewport and history controls

### View cube

#### Home view (H)

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" fill="currentColor">
  <path d="M64 13a11 11 0 1 1 0 22a11 11 0 1 1 0-22zM18 34h8l8 10h60l8-10h8L98 51H30zM64 57L24 112h80z"/>
  </svg>
```

#### Turn around 180° (T)

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round">
  <path d="M21 12a9 9 0 1 1-9-9c2.52 0 4.93 1 6.74 2.74L21 8"/>
  <path d="M21 3v5h-5"/>
  </svg>
```

#### View options

```svg
<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 18 16" fill="currentColor">
  <path d="M0 0h18v3H0zM0 6h18L9 16z"/>
  </svg>
```

### Viewport shading

#### Wireframe

```svg
<svg fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="12" cy="12" r="9"/>
  <ellipse cx="12" cy="12" rx="4" ry="9"/>
  <path d="M3 12h18"/>
  </svg>
```

#### Solid

```svg
<svg fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle fill="currentColor" stroke="none" cx="12" cy="12" r="9"/>
  </svg>
```

#### Material Preview

```svg
<svg fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="12" cy="12" r="9"/>
  <path fill="currentColor" stroke="none" d="M12 3a9 9 0 0 0 0 18z"/>
  <circle cx="16" cy="9" r="1.4" fill="currentColor" stroke="none"/>
  </svg>
```

#### Rendered

```svg
<svg fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <circle cx="11" cy="11" r="7"/>
  <path d="M7.5 9.5a4 4 0 0 1 3-3"/>
  <path d="M4 20.5h14"/>
  <path d="M19 3v4M17 5h4"/>
  </svg>
```

### History playback

#### Beginning

```svg
<svg fill="currentColor" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M6 6h2v12H6zM18 6v12l-8.5-6z"/>
  </svg>
```

#### Back

```svg
<svg fill="currentColor" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M16 6v12l-9-6z"/>
  </svg>
```

#### Play

```svg
<svg fill="currentColor" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M8 5v14l11-7z"/>
  </svg>
```

#### Next

```svg
<svg fill="currentColor" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M8 6v12l9-6z"/>
  </svg>
```

#### End

```svg
<svg fill="currentColor" xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24">
  <path d="M16 6h2v12h-2zM6 6v12l8.5-6z"/>
  </svg>
```

## Shared icons

Different tool names that use the same drawing key.

| Key | Used by |
|---|---|
| `sketch` | Create Sketch, New Sketch |
| `brush` | 3D Brush, 3D Sketch |
| `cps3d` | 3D Control Point Spline, Control Net Analysis |
| `blend` | 3D Blend Curve, Blend Curve |
| `pt` | 3D Point, Point, Sketch points |
| `box` | Box, Select bodies (a face picks its body) |
| `rib` | Rib, Gusset |
| `gear` | Shaft Spline, Change Design Units |
| `fillet` | Fillet, Surface Fillet |
| `chamfer` | Chamfer, Surface Chamfer |
| `trash` | Remove, Delete, Delete Named View |
| `move` | Move / Copy, Transform, Move/Copy Sketch Entities, Move Occurrence, Navigation Bar |
| `fx` | Change Parameters, Configure, Parameters |
| `table` | Display Configuration Table, Config Table, Export Bend Table |
| `pOff` | Offset Plane, Offset Surface |
| `rect` | Rectangle, 2-Point Rectangle |
| `circle` | Circle, Center Diameter Circle |
| `arc` | Arc, 3-Point Arc |
| `xl` | X-Line, Construction Line |
| `cpk` | Control Point Spline with Knots, Fair Surface |
| `dim` | Sketch Dimension, Sketch dimensions |
| `coin` | Coincident, Sketch constraints |
| `ssweep` | Surface Sweep, Path Flange |
| `match` | Match Surface, Continuity Analysis |
| `newcomp` | New Component, Select components (a face picks its component) |
| `gears` | Gear, Insert Gear |
| `contact` | Contact, Check Contact |
| `measure` | Measure, Component Physical Properties |
| `orbit` | Navigate View, Navigation Tool |

## Missing icons

- View › Select › Select
