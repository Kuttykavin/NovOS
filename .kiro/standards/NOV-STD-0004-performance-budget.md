# NOV-STD-0004: Performance Budget
**Status:** Active | **Date:** 2026-07-01

*Performance is a feature. (NovOS Principle 2)*

## Frame Budget

Target: 60fps = 16ms per frame

| Phase | Budget | Notes |
|-------|--------|-------|
| Event processing | 1ms | Event bus drain (max 8 events/frame) |
| App build() | 2ms | View tree construction |
| Layout | 2ms | Position computation |
| Render | 8ms | Canvas → framebuffer |
| Input handling | 1ms | Keyboard + mouse |
| OS overhead | 2ms | Scheduler, timers, network poll |
| **Total** | **16ms** | |

## Memory Budget

| Subsystem | Soft Limit | Hard Limit |
|-----------|-----------|-----------|
| Total heap | 6MB | 8MB |
| Single app state | 64KB | 128KB |
| View tree (per app) | 256KB | 512KB |
| Notification history | 8KB | 16KB |
| Event queue | 4KB | 4KB (fixed) |

## Rules

1. **Measure before optimizing** (Engineering Rule 8)
   Use Dev Overlay to confirm frame time before any optimization.

2. **No allocation in hot paths**
   The render loop must not allocate. Pre-allocate or use fixed buffers.

3. **build() must be fast**
   If build() takes >2ms, the view tree is too complex.
   Split the app into sections. Only rebuild the changed section.

4. **Layout is O(n)**
   The layout engine processes each node once.
   Never re-layout the entire tree for a single widget change.
   (Future: partial layout with dirty regions)

5. **Canvas clipping is free**
   ClippedCanvas clips at the bounds check, not with a scissor rect.
   Apps can draw freely within their content area — no performance penalty.

## Monitoring

Use the Dev Overlay (`dev` shell command) to see:
- Frame count
- Heap usage bar (red at 80%)
- Window count
- Event queue depth

If heap exceeds 80% — profile and fix before shipping.
