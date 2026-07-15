# NOV-STD-0003: Memory Ownership
**Status:** Active | **Date:** 2026-07-01

## Rules

### 1. Global statics use Mutex<T>
All shared mutable state uses `spin::Mutex`.
```rust
pub static STATE: Mutex<AppState> = Mutex::new(AppState::new());
```

### 2. Lock scope must be minimal
Never hold a lock across a call that might acquire another lock.
```rust
// GOOD
let value = STATE.lock().get_num("x", 0);
process(value);

// BAD — holds lock during process()
let lock = STATE.lock();
process(lock.get_num("x", 0)); // lock still held
```

### 3. No allocation in interrupt handlers
IRQ handlers (keyboard, timer, mouse) must never allocate heap memory.
Use fixed-size arrays or ring buffers.

### 4. Heap allocation budget
| Component | Max heap | Rationale |
|-----------|----------|-----------|
| VFS | 2MB | File tree grows |
| NovUI view tree | 512KB | Per-app, freed on close |
| Garage DB | 256KB | Vehicle records |
| Event queue | 4KB | Fixed 64-slot ring buffer |
| Per-app state | 64KB | Key/value store |

### 5. Kernel stacks are leaked intentionally
Kernel task stacks allocated with `alloc::alloc::alloc()` and never freed.
This is correct — kernel stacks live for the OS lifetime.
Document with: `// INTENTIONAL LEAK: kernel stack`

### 6. Physical frame allocator is a bump
`vmem::alloc_frame()` never frees.
Frames for user processes are allocated on spawn, "freed" on process death
(future: add to a free frame list).
